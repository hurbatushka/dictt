//! The translation model: Marian opus-mt-en-ru (CC-BY 4.0), downloaded once into app data.
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

/// A pinned commit of Helsinki-NLP/opus-mt-en-ru (the safetensors conversion), so files never change.
const BASE: &str =
    "https://huggingface.co/Helsinki-NLP/opus-mt-en-ru/resolve/20855d62f29510b14806b4f3eddb289a0065d556";
pub const DIR: &str = "opus-mt-en-ru";

/// name, size in bytes, sha256
pub const FILES: &[(&str, u64, &str)] = &[
    (
        "source.spm",
        802_781,
        "16bebef1389a0b8ab452772c4e35b9e605e5713f8ac7baa71ca701394eaa086d",
    ),
    (
        "vocab.json",
        2_601_758,
        "33e95da3be3fa3b50169c4c46693ba2f29fbf4cb29d99044bd07d72d181fa1e9",
    ),
    (
        "model.safetensors",
        306_967_352,
        "eb1bda1bd256f14435a7904373c8bec152fe0e85503bcecf1373b2dd47a9f03f",
    ),
];

static BUSY: Mutex<()> = Mutex::new(());

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

pub fn total_bytes() -> u64 {
    FILES.iter().map(|f| f.1).sum()
}

pub fn dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("models")
        .join(DIR)
}

/// Every file is there with its full size (the hash is checked once, while downloading).
pub fn ready(app: &AppHandle) -> bool {
    let d = dir(app);
    FILES.iter().all(|(name, size, _)| {
        std::fs::metadata(d.join(name))
            .map(|m| m.len() == *size)
            .unwrap_or(false)
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Copies `from` into `to`, hashing on the way; `tick` gets the bytes copied so far.
pub(crate) fn copy_hashed(
    mut from: impl Read,
    to: &mut impl Write,
    mut tick: impl FnMut(u64),
) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        to.write_all(&buf[..n])?;
        done += n as u64;
        tick(done);
    }
    Ok(hex(&hasher.finalize()))
}

/// Downloads the missing files, checking each one's hash. Progress goes to `subtitles://progress`.
pub fn download(app: &AppHandle) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    let d = dir(app);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let total = total_bytes();
    let mut before = 0u64;
    let mut last = 0u64;
    for (name, size, sha) in FILES {
        let path = d.join(name);
        if std::fs::metadata(&path).map(|m| m.len() == *size).unwrap_or(false) {
            before += size;
            continue;
        }
        log::info!("subtitles: downloading {name}");
        let resp = ureq::get(&format!("{BASE}/{name}"))
            .call()
            .map_err(|e| format!("Не удалось скачать модель перевода: {e}"))?;
        let tmp = d.join(format!("{name}.part"));
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let got = copy_hashed(resp.into_body().into_reader(), &mut out, |done| {
            let all = before + done;
            if all - last >= 512 * 1024 {
                last = all;
                let _ = app.emit("subtitles://progress", Progress { done: all, total });
            }
        });
        drop(out);
        let got = match got {
            Ok(h) => h,
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(format!("Загрузка прервалась: {e}"));
            }
        };
        if got != *sha {
            let _ = std::fs::remove_file(&tmp);
            return Err("Модель перевода скачалась с ошибкой, попробуйте ещё раз".into());
        }
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        before += size;
    }
    let _ = app.emit(
        "subtitles://progress",
        Progress {
            done: total,
            total,
        },
    );
    log::info!("subtitles: translation model ready");
    Ok(())
}

/// Removes the downloaded model (frees ~300 MB).
pub fn remove(app: &AppHandle) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    let d = dir(app);
    if d.exists() {
        std::fs::remove_dir_all(&d).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_while_copying() {
        let mut out = vec![];
        let mut ticks = vec![];
        let h = copy_hashed(&b"abc"[..], &mut out, |d| ticks.push(d)).unwrap();
        assert_eq!(out, b"abc");
        assert_eq!(ticks, vec![3]);
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn catalog_is_sane() {
        assert!(total_bytes() > 300_000_000);
        assert!(FILES.iter().all(|f| f.2.len() == 64));
    }
}
