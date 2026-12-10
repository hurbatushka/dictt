//! Microphone capture: cpal stream (on its own thread) -> mono -> 16 kHz f32 chunks of ~20 ms.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

const TARGET: f64 = 16_000.0;
const CHUNK: usize = 320;

pub struct Recorder {
    stop: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn start(on_chunk: impl FnMut(Vec<f32>) + Send + 'static) -> Result<Recorder, String> {
        let (init_tx, init_rx) = mpsc::channel::<Result<(), String>>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let handle = std::thread::Builder::new()
            .name("dictt-audio".into())
            .spawn(move || match build(on_chunk) {
                Ok(stream) => {
                    let _ = init_tx.send(Ok(()));
                    let _ = stop_rx.recv();
                    drop(stream);
                }
                Err(e) => {
                    let _ = init_tx.send(Err(e));
                }
            })
            .map_err(|e| e.to_string())?;
        let rec = Recorder {
            stop: Some(stop_tx),
            handle: Some(handle),
        };
        match init_rx.recv_timeout(Duration::from_secs(10)) {
            Ok(Ok(())) => Ok(rec),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("Микрофон не отвечает".into()),
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if let Some(tx) = self.stop.take() {
            let _ = tx.send(());
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn build(on_chunk: impl FnMut(Vec<f32>) + Send + 'static) -> Result<Stream, String> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("Микрофон не найден")?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("Микрофон: {e}"))?;
    let proc = Processor::new(
        supported.sample_rate().0 as f64,
        supported.channels() as usize,
        on_chunk,
    );
    let format = supported.sample_format();
    log::info!(
        "microphone: {} ({} Hz, {} ch, {format:?})",
        device.name().unwrap_or_default(),
        supported.sample_rate().0,
        supported.channels()
    );
    let config: StreamConfig = supported.into();
    let stream = match format {
        SampleFormat::F32 => make::<f32>(&device, &config, proc),
        SampleFormat::I16 => make::<i16>(&device, &config, proc),
        SampleFormat::U16 => make::<u16>(&device, &config, proc),
        SampleFormat::I32 => make::<i32>(&device, &config, proc),
        other => Err(format!("Формат звука не поддерживается: {other:?}")),
    }?;
    stream.play().map_err(|e| format!("Микрофон: {e}"))?;
    Ok(stream)
}

fn make<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    mut proc: Processor,
) -> Result<Stream, String>
where
    f32: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                proc.feed(
                    data.iter()
                        .map(|s| <f32 as cpal::FromSample<T>>::from_sample_(*s)),
                )
            },
            |e| log::error!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| format!("Микрофон: {e}"))
}

struct Processor {
    ratio: f64,
    channels: usize,
    pos: f64,
    mono: Vec<f32>,
    out: Vec<f32>,
    frame: Vec<f32>,
    on_chunk: Box<dyn FnMut(Vec<f32>) + Send>,
}

impl Processor {
    fn new(rate: f64, channels: usize, on_chunk: impl FnMut(Vec<f32>) + Send + 'static) -> Self {
        Self {
            ratio: rate / TARGET,
            channels: channels.max(1),
            pos: 0.0,
            mono: Vec::new(),
            out: Vec::new(),
            frame: Vec::new(),
            on_chunk: Box::new(on_chunk),
        }
    }

    fn feed(&mut self, samples: impl Iterator<Item = f32>) {
        for s in samples {
            self.frame.push(s);
            if self.frame.len() == self.channels {
                let sum: f32 = self.frame.iter().sum();
                self.mono.push(sum / self.channels as f32);
                self.frame.clear();
            }
        }
        // box-average resampling: each output sample averages the input window [pos, pos + ratio)
        while self.pos + self.ratio <= self.mono.len() as f64 {
            let (a, b) = (self.pos, self.pos + self.ratio);
            let (mut acc, mut wsum) = (0.0f64, 0.0f64);
            let mut i = a.floor() as usize;
            while (i as f64) < b {
                let w = ((i + 1) as f64).min(b) - (i as f64).max(a);
                acc += self.mono[i] as f64 * w;
                wsum += w;
                i += 1;
            }
            self.out.push((acc / wsum.max(1e-9)) as f32);
            self.pos += self.ratio;
        }
        let used = self.pos.floor() as usize;
        if used > 0 {
            self.mono.drain(..used);
            self.pos -= used as f64;
        }
        while self.out.len() >= CHUNK {
            let chunk: Vec<f32> = self.out.drain(..CHUNK).collect();
            (self.on_chunk)(chunk);
        }
    }
}

pub fn rms(chunk: &[f32]) -> f32 {
    if chunk.is_empty() {
        return 0.0;
    }
    (chunk.iter().map(|x| x * x).sum::<f32>() / chunk.len() as f32).sqrt()
}
