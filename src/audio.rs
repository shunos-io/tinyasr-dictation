use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use tinyasr::SAMPLE_RATE;

enum AudioCmd {
    Start,
    Stop { reply: Sender<Result<Vec<f32>, String>> },
    Shutdown,
}

/// Manages microphone capture on a dedicated thread so `cpal::Stream` never has to cross threads
/// and the mic indicator only lights up while Fn is held down.
pub struct AudioRecorder {
    tx: Sender<AudioCmd>,
}

impl AudioRecorder {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        thread::spawn(move || run_audio_thread(rx));
        Self { tx }
    }

    pub fn start(&self) {
        let _ = self.tx.send(AudioCmd::Start);
    }

    pub fn stop(&self) -> Result<Vec<f32>, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(AudioCmd::Stop { reply: reply_tx })
            .map_err(|_| "audio worker stopped".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "audio worker dropped reply".to_string())?
    }
}

impl Drop for AudioRecorder {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCmd::Shutdown);
    }
}

struct ActiveCapture {
    stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    input_sample_rate: u32,
}

fn run_audio_thread(rx: Receiver<AudioCmd>) {
    let mut active: Option<ActiveCapture> = None;
    let mut last_start_error: Option<String> = None;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            AudioCmd::Start => {
                if active.is_some() {
                    continue;
                }
                match open_capture_stream() {
                    Ok(cap) => {
                        active = Some(cap);
                        last_start_error = None;
                    }
                    Err(err) => {
                        eprintln!("[audio] failed to start recording: {err}");
                        last_start_error = Some(err);
                    }
                }
            }
            AudioCmd::Stop { reply } => {
                let result = if let Some(cap) = active.take() {
                    drop(cap.stream);
                    let mono = cap
                        .samples
                        .lock()
                        .map(|mut buf| std::mem::take(&mut *buf))
                        .unwrap_or_default();
                    let pcm_16k = resample_linear(&mono, cap.input_sample_rate, SAMPLE_RATE);
                    Ok(pcm_16k)
                } else if let Some(err) = last_start_error.take() {
                    Err(err)
                } else {
                    Ok(Vec::new())
                };
                let _ = reply.send(result);
            }
            AudioCmd::Shutdown => {
                drop(active.take());
                break;
            }
        }
    }
}

fn open_capture_stream() -> Result<ActiveCapture, String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| "no default input microphone found".to_string())?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("failed to query default input config: {e}"))?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels.max(1) as usize;
    let input_sample_rate = config.sample_rate.0;

    let samples = Arc::new(Mutex::new(Vec::<f32>::with_capacity(
        input_sample_rate as usize * 10,
    )));
    let err_fn = |err| eprintln!("[audio] stream error: {err}");

    let stream = match sample_format {
        SampleFormat::F32 => {
            let buf = Arc::clone(&samples);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| append_mono(&buf, data, channels, |s| s),
                err_fn,
                None,
            )
        }
        SampleFormat::I16 => {
            let buf = Arc::clone(&samples);
            device.build_input_stream(
                &config,
                move |data: &[i16], _| append_mono(&buf, data, channels, |s| s as f32 / 32768.0),
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let buf = Arc::clone(&samples);
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    append_mono(&buf, data, channels, |s| (s as f32 - 32768.0) / 32768.0)
                },
                err_fn,
                None,
            )
        }
        other => return Err(format!("unsupported microphone sample format: {other:?}")),
    }
    .map_err(|e| format!("failed to build input stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("failed to start input stream: {e}"))?;

    Ok(ActiveCapture {
        stream,
        samples,
        input_sample_rate,
    })
}

fn append_mono<T: Copy>(
    buf: &Arc<Mutex<Vec<f32>>>,
    data: &[T],
    channels: usize,
    to_f32: impl Fn(T) -> f32,
) {
    let Ok(mut out) = buf.lock() else {
        return;
    };
    let inv = 1.0 / channels as f32;
    for frame in data.chunks_exact(channels) {
        let sum: f32 = frame.iter().map(|&s| to_f32(s)).sum();
        out.push((sum * inv).clamp(-1.0, 1.0));
    }
}

/// Linearly resamples mono audio to the target sample rate (good enough for speech ASR).
pub fn resample_linear(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    let last_idx = input.len() - 1;
    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        if idx >= last_idx {
            out.push(input[last_idx]);
        } else {
            let frac = (src_pos - idx as f64) as f32;
            let s0 = input[idx];
            let s1 = input[idx + 1];
            out.push(s0 + (s1 - s0) * frac);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{append_mono, resample_linear};

    #[test]
    fn resample_identity_and_downsample() {
        let src: Vec<f32> = (0..480).map(|i| i as f32 / 480.0).collect();
        assert_eq!(resample_linear(&src, 16_000, 16_000), src);
        let dst = resample_linear(&src, 48_000, 16_000);
        assert_eq!(dst.len(), 160);
        assert!((dst[0] - 0.0).abs() < 1e-6);
        assert!((dst[159] - src[477]).abs() < 0.01);
    }

    #[test]
    fn append_mono_averages_stereo_and_clamps() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let stereo_i16 = [16_384i16, 0, -32_768, -32_768];
        append_mono(&buf, &stereo_i16, 2, |s| s as f32 / 32768.0);
        let stereo_f32 = [1.5f32, 1.5];
        append_mono(&buf, &stereo_f32, 2, |s| s);
        let stereo_u16 = [32_768u16, 49_152];
        append_mono(&buf, &stereo_u16, 2, |s| (s as f32 - 32768.0) / 32768.0);

        let out = buf.lock().unwrap();
        assert_eq!(out.len(), 4);
        assert!((out[0] - 0.25).abs() < 1e-6);
        assert!((out[1] + 1.0).abs() < 1e-6);
        assert!((out[2] - 1.0).abs() < 1e-6);
        assert!((out[3] - 0.25).abs() < 1e-6);
    }
}
