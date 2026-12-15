use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, SizedSample, StreamConfig};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[allow(dead_code)]
#[path = "../src/audio.rs"]
mod recorder;

fn try_stream<T: SizedSample>(
    device: &cpal::Device,
    config: &StreamConfig,
) -> Result<usize, String> {
    let count = Arc::new(AtomicUsize::new(0));
    let received = count.clone();
    let stream = device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                received.fetch_add(data.len(), Ordering::Relaxed);
            },
            |e| eprintln!("stream callback error: {e}"),
            None,
        )
        .map_err(|e| format!("build: {e}"))?;
    stream.play().map_err(|e| format!("play: {e}"))?;
    std::thread::sleep(Duration::from_millis(250));
    Ok(count.load(Ordering::Relaxed))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|arg| arg == "--selected") {
        let devices = recorder::microphones()?;
        for device in &devices {
            println!("available microphone: {}", device.name);
        }
        let device = devices.first().ok_or("No microphone")?;
        println!("opening selected microphone: {}", device.name);
        let count = Arc::new(AtomicUsize::new(0));
        let received = count.clone();
        let stream = recorder::Recorder::start(&device.id, move |chunk| {
            received.fetch_add(chunk.len(), Ordering::Relaxed);
        })?;
        std::thread::sleep(Duration::from_millis(400));
        drop(stream);
        let samples = count.load(Ordering::Relaxed);
        println!(
            "selected microphone: {}, samples at 16 kHz: {samples}",
            device.name
        );
        if samples == 0 {
            return Err("Selected microphone produced no samples".into());
        }
        if recorder::Recorder::start("nonexistent-device", |_| {}).is_ok() {
            return Err("Missing microphone unexpectedly fell back to another device".into());
        }
        println!("PASS: selected device records; unavailable device reports an error.");
        return Ok(());
    }
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("No microphone")?;
    println!("device: {}", device.name()?);
    println!("default: {:?}", device.default_input_config()?);
    let mut working = 0;
    // Audio is counted and discarded; no samples are saved or printed.
    for range in device.supported_input_configs()? {
        for size in [
            BufferSize::Default,
            BufferSize::Fixed(480),
            BufferSize::Fixed(960),
            BufferSize::Fixed(1920),
        ] {
            let mut config: StreamConfig = range.with_max_sample_rate().into();
            config.buffer_size = size;
            let result = match range.sample_format() {
                SampleFormat::F32 => try_stream::<f32>(&device, &config),
                SampleFormat::I16 => try_stream::<i16>(&device, &config),
                SampleFormat::I32 => try_stream::<i32>(&device, &config),
                SampleFormat::U16 => try_stream::<u16>(&device, &config),
                _ => continue,
            };
            if matches!(&result, Ok(count) if *count > 0) {
                working += 1;
            }
            println!("{:?} {:?}: {result:?}", range.sample_format(), config);
        }
    }
    if working == 0 {
        Err("No configuration delivered microphone samples; see errors above".into())
    } else {
        Ok(())
    }
}
