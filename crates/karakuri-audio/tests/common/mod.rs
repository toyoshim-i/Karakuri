//! Shared test fixtures and audio synthesis helpers for `karakuri-audio`.

#![allow(dead_code)]

pub const RATE: u32 = 48_000;

/// Synthesize a click train of length `samples` at `bpm` with a 64-sample linear decay click at sample 0.
pub fn click_train_samples(bpm: f32, samples: usize, amplitude: f32) -> Vec<f32> {
    let period = (60.0 / bpm * RATE as f32) as usize;
    let mut out = vec![0.0; samples];
    let mut at = 0;
    while at < samples {
        for n in 0..64.min(samples - at) {
            out[at + n] = amplitude * (1.0 - n as f32 / 64.0);
        }
        at += period;
    }
    out
}

/// A click train at `bpm`, `seconds` long, with a click at sample 0.
pub fn clicks(bpm: f32, seconds: f32, amplitude: f32) -> Vec<f32> {
    click_train_samples(bpm, (seconds * RATE as f32) as usize, amplitude)
}
