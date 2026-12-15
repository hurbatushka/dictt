//! English -> Russian on this computer: Marian opus-mt-en-ru (candle, CPU), greedy decoding.
use super::spm::{self, Spm};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::marian::{Config, MTModel};
use std::collections::HashMap;
use std::path::Path;

/// Longest input, in tokens: a phrase is cut before that (the model's limit is 512).
const MAX_INPUT: usize = 200;

pub struct Translator {
    model: MTModel,
    cfg: Config,
    spm: Spm,
    vocab: HashMap<String, u32>,
    pieces: Vec<String>,
    unk: u32,
    device: Device,
}

fn err(e: impl std::fmt::Display) -> String {
    format!("перевод: {e}")
}

impl Translator {
    /// `dir` holds model.safetensors, source.spm and vocab.json.
    pub fn load(dir: &Path) -> Result<Translator, String> {
        let spm = Spm::from_bytes(&std::fs::read(dir.join("source.spm")).map_err(err)?)?;
        let vocab: HashMap<String, u32> =
            serde_json::from_slice(&std::fs::read(dir.join("vocab.json")).map_err(err)?)
                .map_err(err)?;
        let mut pieces = vec![String::new(); vocab.values().max().map_or(0, |m| *m as usize + 1)];
        for (p, id) in &vocab {
            pieces[*id as usize] = p.clone();
        }
        let unk = *vocab.get("<unk>").ok_or("перевод: нет <unk> в словаре")?;
        let cfg = Config::opus_mt_en_ru();
        let device = Device::Cpu;
        // SAFETY: the file is ours (app data) and is not changed while mapped.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[dir.join("model.safetensors")], DType::F32, &device)
        }
        .map_err(err)?;
        let model = MTModel::new(&cfg, vb).map_err(err)?;
        Ok(Translator {
            model,
            cfg,
            spm,
            vocab,
            pieces,
            unk,
            device,
        })
    }

    fn ids(&self, text: &str) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .spm
            .encode(text)
            .iter()
            .map(|p| *self.vocab.get(p).unwrap_or(&self.unk))
            .collect();
        ids.truncate(MAX_INPUT);
        ids.push(self.cfg.eos_token_id);
        ids
    }

    pub fn translate(&mut self, text: &str) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        let ids = self.ids(text);
        let max_out = (ids.len() * 3 + 10).min(256);
        self.model.reset_kv_cache();
        let input = Tensor::new(ids.as_slice(), &self.device)
            .and_then(|t| t.unsqueeze(0))
            .map_err(err)?;
        let encoded = self.model.encoder().forward(&input, 0).map_err(err)?;
        let pad = self.cfg.pad_token_id as usize;
        let mut out: Vec<u32> = vec![self.cfg.decoder_start_token_id];
        for step in 0..max_out {
            let ctx = if step == 0 { &out[..] } else { &out[out.len() - 1..] };
            let pos = out.len() - ctx.len();
            let x = Tensor::new(ctx, &self.device)
                .and_then(|t| t.unsqueeze(0))
                .map_err(err)?;
            let logits = self
                .model
                .decode(&x, &encoded, pos)
                .and_then(|l| l.squeeze(0))
                .and_then(|l| l.get(l.dim(0)? - 1))
                .and_then(|l| l.to_vec1::<f32>())
                .map_err(err)?;
            let next = logits
                .iter()
                .enumerate()
                // the padding token is never produced (bad_words_ids in the model config)
                .filter(|(i, _)| *i != pad)
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i as u32)
                .unwrap_or(self.cfg.eos_token_id);
            if next == self.cfg.eos_token_id || looping(&out, next) {
                break;
            }
            out.push(next);
        }
        Ok(spm::detokenize(
            out[1..]
                .iter()
                .filter(|id| **id != self.unk)
                .filter_map(|id| self.pieces.get(*id as usize))
                .map(String::as_str),
        ))
    }
}

/// Greedy decoding sometimes repeats one token forever: stop on the 5th in a row.
fn looping(out: &[u32], next: u32) -> bool {
    out.len() >= 4 && out[out.len() - 4..].iter().all(|t| *t == next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_loops() {
        assert!(!looping(&[1, 2, 2, 2], 2));
        assert!(looping(&[1, 2, 2, 2, 2], 2));
        assert!(!looping(&[2, 2, 2, 2], 3));
    }

    /// DICTT_MT=/path/to/opus-mt-en-ru cargo test translates -- --ignored --nocapture
    #[test]
    #[ignore = "needs the translation model"]
    fn translates() {
        let Ok(dir) = std::env::var("DICTT_MT") else {
            return;
        };
        let t0 = std::time::Instant::now();
        let mut t = Translator::load(Path::new(&dir)).expect("model loads");
        println!("load: {} ms", t0.elapsed().as_millis());
        for s in [
            "Hello, how are you today?",
            "We need to ship the new version before Friday.",
            "I think the meeting went well, but we should talk about the budget next week.",
        ] {
            let t0 = std::time::Instant::now();
            let ru = t.translate(s).unwrap();
            println!("{s} -> {ru} ({} ms)", t0.elapsed().as_millis());
            assert!(ru.chars().any(|c| ('а'..='я').contains(&c.to_lowercase().next().unwrap())));
        }
    }
}
