//! Translation models on disk: downloaded once from a pinned Hugging Face commit (sha256 checked),
//! then the f32 weights are turned into f16 (half the size) and removed.
use super::catalog::Model;
use super::translate::{WEIGHTS, convert};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

const BIN: &str = "model.safetensors";

static BUSY: Mutex<()> = Mutex::new(());

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

fn root(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("models")
        .join("opus-mt")
}

pub fn dir(app: &AppHandle, m: &Model) -> PathBuf {
    root(app).join(m.id)
}

/// The small files have their size and the converted weights are there.
pub fn ready(app: &AppHandle, m: &Model) -> bool {
    let d = dir(app, m);
    d.join(WEIGHTS).exists()
        && m.files.iter().filter(|f| f.0 != BIN).all(|(name, size, _)| {
            std::fs::metadata(d.join(name))
                .map(|x| x.len() == *size)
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

fn fetch(
    m: &Model,
    name: &str,
    sha: &str,
    to: &std::path::Path,
    mut tick: impl FnMut(u64),
) -> Result<(), String> {
    let url = m.url(name);
    let resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("Не удалось скачать модель перевода: {e}"))?;
    let tmp = to.with_extension("part");
    let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let got = copy_hashed(resp.into_body().into_reader(), &mut out, &mut tick);
    drop(out);
    match got {
        Ok(h) if h == sha => std::fs::rename(&tmp, to).map_err(|e| e.to_string()),
        Ok(_) => {
            let _ = std::fs::remove_file(&tmp);
            Err("Модель перевода скачалась с ошибкой, попробуйте ещё раз".into())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(format!("Загрузка прервалась: {e}"))
        }
    }
}

/// Bytes still to download for these models.
pub fn missing_bytes(app: &AppHandle, models: &[&Model]) -> u64 {
    models
        .iter()
        .filter(|m| !ready(app, m))
        .map(|m| m.bytes())
        .sum()
}

/// Downloads and converts the models that are not ready. Progress goes to `subtitles://progress`.
pub fn download(app: &AppHandle, models: &[&Model]) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    let todo: Vec<&&Model> = models.iter().filter(|m| !ready(app, m)).collect();
    let total: u64 = todo.iter().map(|m| m.bytes()).sum();
    let mut before = 0u64;
    let mut last = 0u64;
    for m in todo {
        let d = dir(app, m);
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        log::info!("subtitles: downloading opus-mt-{}", m.id);
        for (name, size, sha) in m.files {
            let path = d.join(name);
            let have = std::fs::metadata(&path).map(|x| x.len() == *size).unwrap_or(false);
            let converted = *name == BIN && d.join(WEIGHTS).exists();
            if !have && !converted {
                fetch(m, name, sha, &path, |done| {
                    let all = before + done;
                    if all - last >= 512 * 1024 {
                        last = all;
                        let _ = app.emit("subtitles://progress", Progress { done: all, total });
                    }
                })?;
            }
            before += size;
        }
        if !d.join(WEIGHTS).exists() {
            let t0 = std::time::Instant::now();
            if m.is_lid() {
                super::lid::convert(&d.join(BIN), &d.join(WEIGHTS))?;
            } else {
                convert(&d.join(BIN), &d.join(WEIGHTS))?;
            }
            log::info!("subtitles: {} converted to f16 in {} ms", m.id, t0.elapsed().as_millis());
        }
        let _ = std::fs::remove_file(d.join(BIN));
    }
    let _ = app.emit("subtitles://progress", Progress { done: total, total });
    Ok(())
}

/// Removes every downloaded translation model.
pub fn remove(app: &AppHandle) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    let d = root(app);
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
}
