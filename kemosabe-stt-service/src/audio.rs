use crate::config::AudioConfig;
use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use parking_lot::Mutex;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct AudioCapture {
    config: AudioConfig,
    current_stream: Arc<Mutex<Option<cpal::Stream>>>,
}

#[derive(Debug, Clone)]
pub struct AudioChunk {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl AudioCapture {
    pub fn new(config: AudioConfig) -> Self {
        Self {
            config,
            current_stream: Arc::new(Mutex::new(None)),
        }
    }

    pub fn list_devices() -> Result<Vec<String>> {
        let host = cpal::default_host();
        let devices = host.input_devices()?;

        let mut device_names = Vec::new();
        for device in devices {
            if let Ok(name) = device.name() {
                device_names.push(name);
            }
        }

        Ok(device_names)
    }

    pub fn get_default_device() -> Result<String> {
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or_else(|| anyhow!("No default input device available"))?;
        device.name().map_err(|e| anyhow!("Failed to get device name: {}", e))
    }

    pub fn start_recording(&self, sender: mpsc::UnboundedSender<AudioChunk>) -> Result<()> {
        let host = cpal::default_host();

        let device = if self.config.device == "default" {
            host.default_input_device()
                .ok_or_else(|| anyhow!("No default input device available"))?
        } else {
            // Try to find device by name
            host.input_devices()?
                .find(|d| d.name().map(|n| n == self.config.device).unwrap_or(false))
                .ok_or_else(|| anyhow!("Device '{}' not found", self.config.device))?
        };

        tracing::info!("Using audio device: {:?}", device.name());

        let supported_config = device.default_input_config()?;
        tracing::info!("Default input config: {:?}", supported_config);

        let config = cpal::StreamConfig {
            channels: self.config.channels,
            sample_rate: cpal::SampleRate(self.config.sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };

        let err_fn = |err| {
            tracing::error!("Audio stream error: {}", err);
        };

        let buffer = Arc::new(Mutex::new(Vec::new()));
        let buffer_clone = buffer.clone();
        let target_sample_rate = self.config.sample_rate;

        let stream = device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let mut buf = buffer_clone.lock();
                buf.extend_from_slice(data);

                // Send chunks of ~100ms
                let chunk_size = (target_sample_rate as usize * 100) / 1000;
                if buf.len() >= chunk_size {
                    let chunk: Vec<f32> = buf.drain(..chunk_size).collect();
                    let _ = sender.send(AudioChunk {
                        samples: chunk,
                        sample_rate: target_sample_rate,
                    });
                }
            },
            err_fn,
            None,
        )?;

        stream.play()?;

        *self.current_stream.lock() = Some(stream);

        tracing::info!("Audio recording started");
        Ok(())
    }

    pub fn stop_recording(&self) -> Result<Vec<f32>> {
        let mut stream_guard = self.current_stream.lock();
        if let Some(stream) = stream_guard.take() {
            drop(stream);
            tracing::info!("Audio recording stopped");
        }
        Ok(Vec::new())
    }
}

/// Voice Activity Detection using a simple energy-based approach
/// For production, this should be replaced with Silero VAD
pub struct SimpleVAD {
    threshold: f32,
    silence_duration_ms: u64,
    sample_rate: u32,
    frames_of_silence: usize,
    max_silence_frames: usize,
}

impl SimpleVAD {
    pub fn new(threshold: f32, silence_duration_ms: u64, sample_rate: u32) -> Self {
        let max_silence_frames = (silence_duration_ms * sample_rate as u64) / (1000 * 100);

        Self {
            threshold,
            silence_duration_ms,
            sample_rate,
            frames_of_silence: 0,
            max_silence_frames: max_silence_frames as usize,
        }
    }

    pub fn process_chunk(&mut self, chunk: &AudioChunk) -> VADResult {
        let energy = self.calculate_energy(&chunk.samples);

        if energy > self.threshold {
            self.frames_of_silence = 0;
            VADResult::Speech
        } else {
            self.frames_of_silence += 1;
            if self.frames_of_silence >= self.max_silence_frames {
                VADResult::EndOfSpeech
            } else {
                VADResult::Silence
            }
        }
    }

    fn calculate_energy(&self, samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }

        let sum: f32 = samples.iter().map(|&s| s * s).sum();
        (sum / samples.len() as f32).sqrt()
    }

    pub fn reset(&mut self) {
        self.frames_of_silence = 0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VADResult {
    Speech,
    Silence,
    EndOfSpeech,
}

pub fn resample_audio(samples: &[f32], from_rate: u32, to_rate: u32) -> Result<Vec<f32>> {
    if from_rate == to_rate {
        return Ok(samples.to_vec());
    }

    // Simple linear interpolation resampling
    // For production, use rubato crate for better quality
    let ratio = to_rate as f64 / from_rate as f64;
    let output_len = (samples.len() as f64 * ratio) as usize;
    let mut output = Vec::with_capacity(output_len);

    for i in 0..output_len {
        let pos = i as f64 / ratio;
        let index = pos as usize;
        let frac = pos - index as f64;

        if index + 1 < samples.len() {
            let sample = samples[index] * (1.0 - frac) as f32 + samples[index + 1] * frac as f32;
            output.push(sample);
        } else if index < samples.len() {
            output.push(samples[index]);
        }
    }

    Ok(output)
}

pub fn convert_to_mono(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels == 1 {
        return samples.to_vec();
    }

    samples
        .chunks(channels)
        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
        .collect()
}
