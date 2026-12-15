//! Which language is spoken: the language head of Whisper tiny (OpenAI, MIT), run with candle on
//! the CPU. A few seconds of speech give the language before the first word is recognized, so the
//! subtitles listen with the right speech model from the start.
use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::{self, Config, audio, model::Whisper};
use std::collections::HashMap;
use std::path::Path;

/// The weights file made from the downloaded model.safetensors by `convert`.
pub const WEIGHTS: &str = "model.f16.safetensors";

fn err(e: impl std::fmt::Display) -> String {
    format!("определение языка: {e}")
}

/// Keeps the downloaded weights as f16: half the size, computed in f32 all the same.
pub fn convert(src: &Path, to: &Path) -> Result<(), String> {
    let tensors: HashMap<String, Tensor> =
        candle_core::safetensors::load(src, &Device::Cpu).map_err(err)?;
    let half: HashMap<String, Tensor> = tensors
        .into_iter()
        .map(|(k, t)| t.to_dtype(DType::F16).map(|t| (k, t)))
        .collect::<candle_core::Result<_>>()
        .map_err(err)?;
    let tmp = to.with_extension("tmp");
    candle_core::safetensors::save(&half, &tmp).map_err(err)?;
    std::fs::rename(&tmp, to).map_err(err)
}

/// Mel filters of Whisper (librosa's, Slaney scale and norm): `n_mels` rows of `1 + n_fft / 2`.
fn mel_filters(sr: f64, n_fft: usize, n_mels: usize) -> Vec<f32> {
    let f_sp = 200.0 / 3.0;
    let (min_log_hz, min_log_mel) = (1000.0, 1000.0 / f_sp);
    let logstep = 6.4f64.ln() / 27.0;
    let to_mel = |f: f64| {
        if f < min_log_hz {
            f / f_sp
        } else {
            min_log_mel + (f / min_log_hz).ln() / logstep
        }
    };
    let to_hz = |m: f64| {
        if m < min_log_mel {
            m * f_sp
        } else {
            min_log_hz * ((m - min_log_mel) * logstep).exp()
        }
    };
    let bins = 1 + n_fft / 2;
    let fft: Vec<f64> = (0..bins).map(|k| k as f64 * sr / n_fft as f64).collect();
    let top = to_mel(sr / 2.0);
    let pts: Vec<f64> = (0..n_mels + 2)
        .map(|i| to_hz(top * i as f64 / (n_mels + 1) as f64))
        .collect();
    let mut w = vec![0f32; n_mels * bins];
    for i in 0..n_mels {
        let (lo, mid, hi) = (pts[i], pts[i + 1], pts[i + 2]);
        let norm = 2.0 / (hi - lo);
        for (k, &f) in fft.iter().enumerate() {
            let v = ((f - lo) / (mid - lo)).min((hi - f) / (hi - mid)).max(0.0);
            w[i * bins + k] = (v * norm) as f32;
        }
    }
    w
}

pub struct Lid {
    model: Whisper,
    filters: Vec<f32>,
    sot: u32,
    /// language code and its token
    langs: Vec<(String, u32)>,
    device: Device,
}

impl Lid {
    /// `dir`: config.json, added_tokens.json and the f16 weights.
    pub fn load(dir: &Path) -> Result<Lid, String> {
        let device = Device::Cpu;
        let cfg: Config =
            serde_json::from_slice(&std::fs::read(dir.join("config.json")).map_err(err)?)
                .map_err(err)?;
        let tokens: HashMap<String, u32> =
            serde_json::from_slice(&std::fs::read(dir.join("added_tokens.json")).map_err(err)?)
                .map_err(err)?;
        let sot = *tokens
            .get(whisper::SOT_TOKEN)
            .ok_or_else(|| err("нет начального токена"))?;
        // language tokens follow the start one: <|en|>, <|zh|>, ... up to <|translate|>
        let mut langs: Vec<(String, u32)> = tokens
            .iter()
            .filter_map(|(t, &id)| {
                let code = t.strip_prefix("<|")?.strip_suffix("|>")?;
                let is_lang = id > sot
                    && code.len() <= 3
                    && code.chars().all(|c| c.is_ascii_lowercase());
                is_lang.then(|| (code.to_string(), id))
            })
            .collect();
        langs.sort_by_key(|(_, id)| *id);
        // SAFETY: the file is ours, written by `convert`, and not changed while mapped
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[dir.join(WEIGHTS)], DType::F32, &device)
        }
        .map_err(err)?;
        let model = Whisper::load(&vb, cfg.clone()).map_err(err)?;
        Ok(Lid {
            model,
            filters: mel_filters(whisper::SAMPLE_RATE as f64, whisper::N_FFT, cfg.num_mel_bins),
            sot,
            langs,
            device,
        })
    }

    /// The language of `pcm` (16 kHz, a few seconds of speech) among `allowed` (all when empty),
    /// with its probability among all languages the model knows.
    pub fn detect(&mut self, pcm: &[f32], allowed: &[&str]) -> Result<(String, f32), String> {
        let n_mels = self.model.config.num_mel_bins;
        let mut pcm = pcm.to_vec();
        pcm.truncate(whisper::N_SAMPLES);
        let mel = audio::pcm_to_mel(&self.model.config, &pcm, &self.filters);
        let frames = mel.len() / n_mels;
        let mel = Tensor::from_vec(mel, (1, n_mels, frames), &self.device).map_err(err)?;
        let mel = mel.narrow(2, 0, frames.min(whisper::N_FRAMES)).map_err(err)?;
        let features = self.model.encoder.forward(&mel, true).map_err(err)?;
        let tokens = Tensor::new(&[[self.sot]], &self.device).map_err(err)?;
        let ys = self.model.decoder.forward(&tokens, &features, true).map_err(err)?;
        let logits = self
            .model
            .decoder
            .final_linear(&ys.i(..1).map_err(err)?)
            .and_then(|l| l.i(0))
            .and_then(|l| l.i(0))
            .map_err(err)?;
        let ids: Vec<u32> = self.langs.iter().map(|(_, id)| *id).collect();
        let ids = Tensor::new(ids.as_slice(), &self.device).map_err(err)?;
        let probs: Vec<f32> = candle_nn::ops::softmax(
            &logits.index_select(&ids, 0).map_err(err)?,
            candle_core::D::Minus1,
        )
        .and_then(|p| p.to_vec1())
        .map_err(err)?;
        self.langs
            .iter()
            .zip(probs)
            .filter(|((code, _), _)| allowed.is_empty() || allowed.contains(&code.as_str()))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|((code, _), p)| (code.clone(), p))
            .ok_or_else(|| err("нет языков"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mel_filters_look_like_whisper() {
        let f = mel_filters(16000.0, 400, 80);
        assert_eq!(f.len(), 80 * 201);
        // every filter is a triangle: non-negative, not empty
        for row in f.chunks(201) {
            assert!(row.iter().all(|&v| v >= 0.0));
            assert!(row.iter().any(|&v| v > 0.0));
        }
        // filters go up in frequency
        let peak = |row: &[f32]| (0..row.len()).max_by(|&a, &b| row[a].total_cmp(&row[b])).unwrap();
        let peaks: Vec<usize> = f.chunks(201).map(peak).collect();
        assert!(peaks.windows(2).all(|w| w[0] <= w[1]));
    }

    /// DICTT_LID=<dir with config.json, added_tokens.json, model.safetensors>
    /// DICTT_SPEECH=<f32le 16 kHz> DICTT_LANG=<expected code>
    #[test]
    #[ignore = "needs the Whisper model and recorded speech"]
    fn detects_spoken_language() {
        let (Ok(dir), Ok(speech), Ok(want)) = (
            std::env::var("DICTT_LID"),
            std::env::var("DICTT_SPEECH"),
            std::env::var("DICTT_LANG"),
        ) else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        if !dir.join(WEIGHTS).exists() {
            convert(&dir.join("model.safetensors"), &dir.join(WEIGHTS)).unwrap();
        }
        let t0 = std::time::Instant::now();
        let mut lid = Lid::load(&dir).unwrap();
        println!("loaded in {} ms", t0.elapsed().as_millis());
        let bytes = std::fs::read(speech).unwrap();
        let pcm: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        let mut wrong = 0;
        for secs in [1.5f32, 2.0, 3.0, 4.0, 5.0] {
            let n = (secs * 16000.0) as usize;
            let t0 = std::time::Instant::now();
            let any = lid.detect(&pcm[..n.min(pcm.len())], &[]).unwrap();
            let ours = lid
                .detect(&pcm[..n.min(pcm.len())], &["en", "ru", "uk", "es", "it", "pt"])
                .unwrap();
            println!(
                "{secs} s: {any:?}, among ours {ours:?}, {} ms each",
                t0.elapsed().as_millis() / 2
            );
            if secs >= 3.0 && ours.0 != want {
                wrong += 1;
            }
        }
        assert_eq!(wrong, 0);
    }
}
