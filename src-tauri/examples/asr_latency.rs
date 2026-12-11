//! Reproducible streaming latency check using the bundled phrase, without a microphone.
//! cargo run --release --example asr_latency -- 4
use std::path::Path;
use std::time::{Duration, Instant};
use tinyasr::{Event, Models, Options, Session};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let asr = std::fs::read(root.join("models/en-ru-uk.tzf"))?;
    let vad = std::fs::read(root.join("models/silero_vad.onnx"))?;
    let bytes = std::fs::read(root.join("src-tauri/tests/fixtures/privet.f32"))?;
    let audio: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|p| f32::from_le_bytes(p.try_into().unwrap()))
        .collect();
    let seconds = audio.len() as f64 / tinyasr::SAMPLE_RATE as f64;
    let mut models = Models::load(tinyasr::Files {
        asr: &asr,
        vad: &vad,
    })?;
    let threads = std::env::args()
        .nth(1)
        .map(|arg| arg.parse())
        .transpose()?
        .unwrap_or(4);
    models.set_threads(threads);
    let start = Instant::now();
    let mut session = Session::new(&models, &["ru"], Options::default());
    let mut first_partial = None;
    let mut text = String::new();
    let mut handle = |events: Vec<Event>| {
        for event in events {
            match event {
                Event::Commit(words) => {
                    for word in words {
                        if !text.is_empty() && !word.join {
                            text.push(' ');
                        }
                        text.push_str(&word.text);
                    }
                }
                Event::Partial { open, tail } if !open.is_empty() || !tail.is_empty() => {
                    first_partial.get_or_insert_with(|| start.elapsed().as_millis());
                }
                _ => (),
            }
        }
    };
    let pad = vec![0.0; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    handle(session.push(&pad));
    let mut max_lag = Duration::ZERO;
    for (i, chunk) in audio.chunks(320).enumerate() {
        let captured = Duration::from_secs_f64(((i + 1) as f64 * 0.02).min(seconds));
        if let Some(wait) = (start + captured).checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        handle(session.push(chunk));
        max_lag = max_lag.max(start.elapsed().saturating_sub(captured));
    }
    let before_finish = Instant::now();
    handle(session.push(&pad));
    handle(session.finish());
    println!("audio_seconds={seconds:.3} threads={threads}");
    println!(
        "first_text_ms={first_partial:?} max_stream_lag_ms={} finish_ms={} stop_latency_ms={}",
        max_lag.as_millis(),
        before_finish.elapsed().as_millis(),
        start
            .elapsed()
            .saturating_sub(Duration::from_secs_f64(seconds))
            .as_millis()
    );
    println!("transcript: {text}");
    Ok(())
}
