//! One Marian (opus-mt) translation model on this computer: candle on the CPU, greedy decoding.
//! Weights are kept as f16 safetensors (half the size of the downloaded .bin) and computed in f32.
use super::spm::{self, Spm};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::marian::{Config, MTModel};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

/// The weights file made from the downloaded model.safetensors by `convert`.
pub const WEIGHTS: &str = "model.f16.safetensors";

/// The fields of the model's config.json that are needed; older models lack some of them.
#[derive(Deserialize)]
struct RawConfig {
    vocab_size: usize,
    decoder_vocab_size: Option<usize>,
    #[serde(default = "d512")]
    max_position_embeddings: usize,
    encoder_layers: usize,
    encoder_ffn_dim: usize,
    encoder_attention_heads: usize,
    decoder_layers: usize,
    decoder_ffn_dim: usize,
    decoder_attention_heads: usize,
    activation_function: candle_nn::Activation,
    d_model: usize,
    decoder_start_token_id: Option<u32>,
    #[serde(default = "yes")]
    scale_embedding: bool,
    pad_token_id: u32,
    eos_token_id: u32,
    forced_eos_token_id: Option<u32>,
    share_encoder_decoder_embeddings: Option<bool>,
}

fn d512() -> usize {
    512
}
fn yes() -> bool {
    true
}

pub(crate) fn config(json: &[u8]) -> Result<Config, String> {
    let r: RawConfig = serde_json::from_slice(json).map_err(err)?;
    Ok(Config {
        vocab_size: r.vocab_size,
        decoder_vocab_size: Some(r.decoder_vocab_size.unwrap_or(r.vocab_size)),
        max_position_embeddings: r.max_position_embeddings,
        encoder_layers: r.encoder_layers,
        encoder_ffn_dim: r.encoder_ffn_dim,
        encoder_attention_heads: r.encoder_attention_heads,
        decoder_layers: r.decoder_layers,
        decoder_ffn_dim: r.decoder_ffn_dim,
        decoder_attention_heads: r.decoder_attention_heads,
        use_cache: true,
        is_encoder_decoder: true,
        activation_function: r.activation_function,
        d_model: r.d_model,
        decoder_start_token_id: r.decoder_start_token_id.unwrap_or(r.pad_token_id),
        scale_embedding: r.scale_embedding,
        pad_token_id: r.pad_token_id,
        eos_token_id: r.eos_token_id,
        forced_eos_token_id: r.forced_eos_token_id.unwrap_or(r.eos_token_id),
        share_encoder_decoder_embeddings: r.share_encoder_decoder_embeddings.unwrap_or(true),
    })
}

/// The downloaded f32 model.safetensors -> f16 safetensors with only what candle's Marian reads
/// (the shared embedding, the layers and the logits bias). Written next to `to`, then renamed.
pub fn convert(bin: &Path, to: &Path) -> Result<(), String> {
    // the .bin files of these models use PyTorch's old format, which candle cannot read:
    // the safetensors conversions on Hugging Face are used instead
    let mut tensors: HashMap<String, Tensor> =
        candle_core::safetensors::load(bin, &Device::Cpu).map_err(err)?;
    // older files keep the shared embedding only under the encoder's name
    if !tensors.contains_key("model.shared.weight") {
        let e = tensors
            .get("model.encoder.embed_tokens.weight")
            .cloned()
            .ok_or("перевод: в модели нет словаря")?;
        tensors.insert("model.shared.weight".into(), e);
    }
    let keep: HashMap<String, Tensor> = tensors
        .into_iter()
        .filter(|(k, _)| {
            !k.ends_with("embed_tokens.weight")
                && !k.ends_with("embed_positions.weight")
                && k != "lm_head.weight"
        })
        .map(|(k, t)| t.to_dtype(DType::F16).map(|t| (k, t)))
        .collect::<candle_core::Result<_>>()
        .map_err(err)?;
    let tmp = to.with_extension("tmp");
    candle_core::safetensors::save(&keep, &tmp).map_err(err)?;
    std::fs::rename(&tmp, to).map_err(err)
}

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
    /// `dir` holds the f16 weights, config.json, source.spm and vocab.json.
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
        let cfg = config(&std::fs::read(dir.join("config.json")).map_err(err)?)?;
        let device = Device::Cpu;
        // SAFETY: the file is ours (app data) and is not changed while mapped.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[dir.join(WEIGHTS)], DType::F32, &device)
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

    /// `tag`: the target-language token of a multi-target model (">>pt<<").
    fn ids(&self, text: &str, tag: Option<&str>) -> Vec<u32> {
        let mut ids: Vec<u32> = tag.and_then(|t| self.vocab.get(t)).copied().into_iter().collect();
        ids.extend(
            self.spm
                .encode(text)
                .iter()
                .map(|p| *self.vocab.get(p).unwrap_or(&self.unk)),
        );
        ids.truncate(MAX_INPUT);
        ids.push(self.cfg.eos_token_id);
        ids
    }

    pub fn translate(&mut self, text: &str, tag: Option<&str>) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        let ids = self.ids(text, tag);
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

    #[test]
    fn reads_old_and_new_configs() {
        let new = br#"{"vocab_size":62518,"decoder_vocab_size":62518,"max_position_embeddings":512,
            "encoder_layers":6,"encoder_ffn_dim":2048,"encoder_attention_heads":8,"decoder_layers":6,
            "decoder_ffn_dim":2048,"decoder_attention_heads":8,"activation_function":"swish","d_model":512,
            "decoder_start_token_id":62517,"scale_embedding":true,"pad_token_id":62517,"eos_token_id":0,
            "forced_eos_token_id":0,"share_encoder_decoder_embeddings":true,"extra":1}"#;
        let c = config(new).unwrap();
        assert_eq!(c.decoder_vocab_size, Some(62518));
        assert_eq!(c.activation_function, candle_nn::Activation::Swish);
        // en-ROMANCE style: no decoder vocab, no start token, no sharing flag
        let old = br#"{"vocab_size":65001,"encoder_layers":6,"encoder_ffn_dim":2048,
            "encoder_attention_heads":8,"decoder_layers":6,"decoder_ffn_dim":2048,
            "decoder_attention_heads":8,"activation_function":"swish","d_model":512,
            "pad_token_id":65000,"eos_token_id":0}"#;
        let c = config(old).unwrap();
        assert_eq!(c.decoder_vocab_size, Some(65001));
        assert_eq!(c.decoder_start_token_id, 65000);
        assert!(c.share_encoder_decoder_embeddings);
    }
}
