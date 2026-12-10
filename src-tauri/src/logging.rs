//! Log to a file in the system log folder (and stderr), so problems on users' machines can be read.
//! macOS: ~/Library/Logs/by.ivan.dictt/dictt.log, Windows: %LOCALAPPDATA%\by.ivan.dictt\logs\dictt.log.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

const MAX_BYTES: u64 = 2 * 1024 * 1024;

pub fn dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    return std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Logs/by.ivan.dictt"));
    #[cfg(target_os = "windows")]
    return std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("by.ivan.dictt").join("logs"));
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state/dictt"));
}

struct Tee(Option<Mutex<std::fs::File>>);

impl Write for Tee {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let _ = std::io::stderr().write_all(buf);
        if let Some(f) = &self.0
            && let Ok(mut f) = f.lock()
        {
            let _ = f.write_all(buf);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn init() {
    let file = dir().and_then(|d| {
        std::fs::create_dir_all(&d).ok()?;
        let path = d.join("dictt.log");
        // keep the log small: start over when it grows past 2 MB
        let big = std::fs::metadata(&path)
            .map(|m| m.len() > MAX_BYTES)
            .unwrap_or(false);
        OpenOptions::new()
            .create(true)
            .append(!big)
            .write(true)
            .truncate(big)
            .open(path)
            .ok()
    });
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        .target(env_logger::Target::Pipe(Box::new(
            Tee(file.map(Mutex::new)),
        )))
        .try_init();
    log::info!(
        "dictt {} on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        default_hook(info);
    }));
}

pub fn open_dir() {
    let Some(d) = dir() else { return };
    let _ = std::fs::create_dir_all(&d);
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&d).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(&d).spawn();
}
