//! Microphone capture: cpal stream (on its own thread) -> mono -> 16 kHz f32 chunks of ~20 ms.
use base64::Engine;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

const TARGET: f64 = 16_000.0;
const CHUNK: usize = 320;
type NativeCapture = Box<dyn FnMut(&[f32], u32, u16) + Send>;

#[derive(Default)]
struct TestRecording {
    rate: u32,
    channels: u16,
    pcm: Vec<i16>,
}

impl TestRecording {
    fn append(&mut self, data: &[f32], rate: u32, channels: u16) {
        self.rate = rate;
        self.channels = channels;
        let limit = (rate as usize * channels as usize * 5).min(2_000_000);
        let remaining = limit.saturating_sub(self.pcm.len());
        let count = data.len().min(remaining) / channels as usize * channels as usize;
        self.pcm.extend(data[..count].iter().map(|sample| {
            let sample = if sample.is_finite() {
                sample.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            (sample * if sample < 0.0 { 32768.0 } else { 32767.0 }).round() as i16
        }));
    }

    fn wav(&self) -> Vec<u8> {
        if self.pcm.is_empty() {
            return vec![];
        }
        let data_len = (self.pcm.len() * 2) as u32;
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&self.channels.to_le_bytes());
        bytes.extend_from_slice(&self.rate.to_le_bytes());
        bytes.extend_from_slice(&(self.rate * self.channels as u32 * 2).to_le_bytes());
        bytes.extend_from_slice(&(self.channels * 2).to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        for sample in &self.pcm {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        bytes
    }
}

static MICROPHONE_TEST: Mutex<Option<(String, Arc<AtomicBool>)>> = Mutex::new(None);

pub struct MicrophoneTest {
    id: String,
    cancelled: Arc<AtomicBool>,
}

impl Drop for MicrophoneTest {
    fn drop(&mut self) {
        if let Ok(mut active) = MICROPHONE_TEST.lock()
            && active.as_ref().is_some_and(|(id, _)| id == &self.id)
        {
            *active = None;
        }
    }
}

impl MicrophoneTest {
    pub fn begin(id: String) -> Result<Self, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let mut active = MICROPHONE_TEST.lock().map_err(|e| e.to_string())?;
        if active.is_some() {
            return Err("Проверка микрофона уже запущена".into());
        }
        *active = Some((id.clone(), cancelled.clone()));
        Ok(Self { id, cancelled })
    }
}

pub fn microphone_test_running() -> bool {
    MICROPHONE_TEST
        .lock()
        .map(|active| active.is_some())
        .unwrap_or(false)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MicrophoneTestResult {
    pub has_signal: bool,
    pub received_audio: bool,
    pub cancelled: bool,
    pub wav_base64: String,
}

pub fn stop_microphone_test(test_id: &str) {
    if let Ok(active) = MICROPHONE_TEST.lock()
        && let Some((id, cancelled)) = active.as_ref()
        && id == test_id
    {
        cancelled.store(true, Ordering::Relaxed);
    }
}

/// A short capture with level updates only: no speech recognition or text insertion.
pub fn test_microphone(
    microphone: &str,
    test: MicrophoneTest,
    mut on_level: impl FnMut(f32) + Send + 'static,
) -> Result<MicrophoneTestResult, String> {
    if test.cancelled.load(Ordering::Relaxed) {
        return Ok(MicrophoneTestResult {
            has_signal: false,
            received_audio: false,
            cancelled: true,
            wav_base64: String::new(),
        });
    }
    let samples = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicU32::new(0));
    let (received, highest) = (samples.clone(), peak.clone());
    let stream_error = Arc::new(Mutex::new(None::<String>));
    let errors = stream_error.clone();
    let recording = Arc::new(Mutex::new(TestRecording::default()));
    let capture = recording.clone();
    let mut last = Instant::now() - Duration::from_secs(1);
    let recorder = Recorder::start_with_error(
        microphone,
        move |chunk| {
            received.fetch_add(chunk.len(), Ordering::Relaxed);
            let volume = rms(&chunk).clamp(0.0, 1.0);
            highest.fetch_max(volume.to_bits(), Ordering::Relaxed);
            if last.elapsed() >= Duration::from_millis(50) {
                on_level((volume * 8.0).min(1.0));
                last = Instant::now();
            }
        },
        move |error| {
            if let Ok(mut stored) = errors.lock() {
                *stored = Some(error);
            }
        },
        Some(Box::new(move |data, rate, channels| {
            if let Ok(mut recording) = capture.lock() {
                recording.append(data, rate, channels);
            }
        })),
    )?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until && !test.cancelled.load(Ordering::Relaxed) {
        if stream_error.lock().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    drop(recorder);
    if let Some(error) = stream_error.lock().map_err(|e| e.to_string())?.take() {
        return Err(format!("Ошибка микрофона: {error}"));
    }
    let cancelled = test.cancelled.load(Ordering::Relaxed);
    let received_audio = samples.load(Ordering::Relaxed) > 0;
    if !received_audio && !cancelled {
        return Err("Микрофон открылся, но аудиоданные не поступают. Проверьте подключение и разрешения на запись.".into());
    }
    Ok(MicrophoneTestResult {
        has_signal: f32::from_bits(peak.load(Ordering::Relaxed)) >= 0.003,
        received_audio,
        cancelled,
        wav_base64: base64::engine::general_purpose::STANDARD
            .encode(recording.lock().map_err(|e| e.to_string())?.wav()),
    })
}

#[cfg(test)]
mod microphone_test_tests {
    use super::*;

    #[test]
    fn wav_preserves_native_rate_channels_and_sample_order() {
        let mut recording = TestRecording::default();
        recording.append(&[-1.0, 1.0, 0.5, -0.5], 48_000, 2);
        let wav = recording.wav();
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 2);
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 48_000);
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 8);
        let decoded: Vec<i16> = wav[44..]
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes(pair.try_into().unwrap()))
            .collect();
        assert_eq!(decoded, vec![-32768, 32767, 16384, -16384]);
    }

    #[test]
    fn recording_is_limited_to_five_seconds_and_complete_frames() {
        let mut recording = TestRecording::default();
        recording.append(&vec![0.25; 48_000 * 2 * 6 + 1], 48_000, 2);
        assert_eq!(recording.pcm.len(), 48_000 * 2 * 5);
        recording.append(&[0.5, 0.5], 48_000, 2);
        assert_eq!(recording.pcm.len(), 48_000 * 2 * 5);
    }

    #[test]
    fn cancellation_and_cleanup_are_scoped_to_the_current_test() {
        let first = MicrophoneTest::begin("first".into()).unwrap();
        assert!(MicrophoneTest::begin("overlapping".into()).is_err());
        stop_microphone_test("old-test");
        assert!(!first.cancelled.load(Ordering::Relaxed));
        stop_microphone_test("first");
        assert!(first.cancelled.load(Ordering::Relaxed));
        drop(first);
        let second = MicrophoneTest::begin("second".into()).unwrap();
        stop_microphone_test("first");
        assert!(!second.cancelled.load(Ordering::Relaxed));
        drop(second);
        assert!(!microphone_test_running());
    }
}

#[derive(Serialize)]
pub struct Microphone {
    pub id: String,
    pub name: String,
}

fn device_id(name: &str, occurrence: usize) -> String {
    // Names remain stable when an unrelated device is added or removed.
    // The occurrence also distinguishes devices with identical display names.
    serde_json::to_string(&(name, occurrence)).expect("serializing a device name")
}

fn input_devices(host: &cpal::Host) -> Result<Vec<(Microphone, cpal::Device)>, String> {
    let mut names = HashMap::<String, usize>::new();
    let mut devices = Vec::new();
    for device in host
        .input_devices()
        .map_err(|e| format!("Не удалось получить микрофоны: {e}"))?
    {
        let name = match device.name() {
            Ok(name) => name,
            Err(e) => {
                log::warn!("cannot read microphone name: {e}");
                continue;
            }
        };
        let occurrence = names.entry(name.clone()).or_default();
        let id = device_id(&name, *occurrence);
        let name = if *occurrence == 0 {
            name
        } else {
            format!("{name} ({})", *occurrence + 1)
        };
        *occurrence += 1;
        devices.push((Microphone { id, name }, device));
    }
    Ok(devices)
}

pub fn microphones() -> Result<Vec<Microphone>, String> {
    Ok(input_devices(&cpal::default_host())?
        .into_iter()
        .map(|(info, _)| info)
        .collect())
}

fn input_device(host: &cpal::Host, selected: &str) -> Result<cpal::Device, String> {
    if selected.is_empty() {
        return host
            .default_input_device()
            .ok_or("Микрофон не найден".into());
    }
    input_devices(host)?.into_iter().find(|(info, _)| info.id == selected)
        .map(|(_, device)| device)
        .ok_or("Выбранный микрофон недоступен. Подключите его или выберите другой в разделе «Микрофон».".into())
}

/// Not a device name: the default output device, recorded as loopback (Windows only).
const SPEAKERS: &str = "\u{0}speakers";

/// Downmixes and resamples interleaved audio of any rate to the recognizer's 16 kHz mono chunks.
pub struct Resampler(Processor);

impl Resampler {
    pub fn new(
        rate: f64,
        channels: usize,
        on_chunk: impl FnMut(Vec<f32>) + Send + 'static,
    ) -> Self {
        Self(Processor::new(rate, channels, on_chunk))
    }

    pub fn feed(&mut self, samples: impl Iterator<Item = f32>) {
        self.0.feed(samples)
    }
}

pub struct Recorder {
    stop: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn start(
        microphone: &str,
        on_chunk: impl FnMut(Vec<f32>) + Send + 'static,
    ) -> Result<Recorder, String> {
        Self::start_with_error(microphone, on_chunk, |_| {}, None)
    }

    /// What the computer plays (Windows: WASAPI loopback of the default output device).
    #[cfg(target_os = "windows")]
    pub fn start_speakers(
        on_chunk: impl FnMut(Vec<f32>) + Send + 'static,
    ) -> Result<Recorder, String> {
        Self::start_with_error(SPEAKERS, on_chunk, |_| {}, None)
    }

    fn start_with_error(
        microphone: &str,
        on_chunk: impl FnMut(Vec<f32>) + Send + 'static,
        on_error: impl FnMut(String) + Send + 'static,
        on_native: Option<NativeCapture>,
    ) -> Result<Recorder, String> {
        let microphone = microphone.to_string();
        let (init_tx, init_rx) = mpsc::channel::<Result<(), String>>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let handle = std::thread::Builder::new()
            .name("dictt-audio".into())
            .spawn(
                move || match build(&microphone, on_chunk, on_error, on_native) {
                    Ok((stream, slot)) => {
                        let _ = init_tx.send(Ok(()));
                        let _ = stop_rx.recv();
                        // cpal 0.15 on macOS never frees the stream of a device picked by name
                        // (not the system default): its disconnect listener holds the stream
                        // itself. Dropping alone leaves the microphone on for good, so stop it
                        // explicitly and empty the callback, which releases what it captured.
                        let _ = stream.pause();
                        if let Ok(mut p) = slot.lock() {
                            p.take();
                        }
                        drop(stream);
                    }
                    Err(e) => {
                        let _ = init_tx.send(Err(e));
                    }
                },
            )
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

fn build(
    microphone: &str,
    on_chunk: impl FnMut(Vec<f32>) + Send + 'static,
    on_error: impl FnMut(String) + Send + 'static,
    on_native: Option<NativeCapture>,
) -> Result<(Stream, Slot), String> {
    let host = cpal::default_host();
    let (device, supported) = if microphone == SPEAKERS {
        // WASAPI records what an output device plays when an input stream is built on it
        let device = host
            .default_output_device()
            .ok_or("Не найдено устройство вывода звука")?;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("Звук системы: {e}"))?;
        (device, supported)
    } else {
        let device = input_device(&host, microphone)?;
        let supported = device
            .default_input_config()
            .map_err(|e| format!("Микрофон: {e}"))?;
        (device, supported)
    };
    let mut proc = Processor::new(
        supported.sample_rate().0 as f64,
        supported.channels() as usize,
        on_chunk,
    );
    proc.on_native = on_native;
    let format = supported.sample_format();
    log::info!(
        "microphone: {} ({} Hz, {} ch, {format:?})",
        device.name().unwrap_or_default(),
        supported.sample_rate().0,
        supported.channels()
    );
    let config: StreamConfig = supported.into();
    let slot: Slot = Arc::new(Mutex::new(Some(proc)));
    let s = slot.clone();
    let stream = match format {
        SampleFormat::F32 => make::<f32>(&device, &config, s, on_error),
        SampleFormat::I16 => make::<i16>(&device, &config, s, on_error),
        SampleFormat::U16 => make::<u16>(&device, &config, s, on_error),
        SampleFormat::I32 => make::<i32>(&device, &config, s, on_error),
        other => Err(format!("Формат звука не поддерживается: {other:?}")),
    }?;
    stream.play().map_err(|e| format!("Микрофон: {e}"))?;
    Ok((stream, slot))
}

/// The processor behind the audio callback; emptied when recording stops.
type Slot = Arc<Mutex<Option<Processor>>>;

fn make<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    slot: Slot,
    mut on_error: impl FnMut(String) + Send + 'static,
) -> Result<Stream, String>
where
    f32: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                let Ok(mut guard) = slot.lock() else { return };
                let Some(proc) = guard.as_mut() else { return };
                if let Some(capture) = &mut proc.on_native {
                    let samples: Vec<f32> = data
                        .iter()
                        .map(|s| <f32 as cpal::FromSample<T>>::from_sample_(*s))
                        .collect();
                    capture(&samples, proc.native_rate, proc.channels as u16);
                    proc.feed(samples.into_iter());
                } else {
                    proc.feed(
                        data.iter()
                            .map(|s| <f32 as cpal::FromSample<T>>::from_sample_(*s)),
                    );
                }
            },
            move |e| {
                log::error!("audio stream error: {e}");
                on_error(e.to_string());
            },
            None,
        )
        .map_err(|e| format!("Микрофон: {e}"))
}

struct Processor {
    native_rate: u32,
    on_native: Option<NativeCapture>,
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
            native_rate: rate as u32,
            on_native: None,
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
