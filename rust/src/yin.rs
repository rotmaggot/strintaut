//! YIN pitch detection algorithm implementation for monophonic guitar signals.

use std::f32::consts::E;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchEstimate {
    pub freq_hz: f32,
    pub clarity: f32, // 0.0..=1.0, higher = more confident
}

pub fn yin_pitch(samples: &[f32], sample_rate: u32, threshold: f32) -> Option<PitchEstimate> {
    if sample_rate == 0 || samples.len() < 2 * (sample_rate / 60) as usize {
        return None;
    }

    let max_tau = (sample_rate / 60) as usize;
    let min_tau = (sample_rate / 1400) as usize;
    let W = samples.len() / 2;

    let mut d = vec![0.0; max_tau + 1];
    let mut cmnd = vec![0.0; max_tau + 1];

    for t in 1..=max_tau {
        d[t] = (0..W).map(|j| (samples[j] - samples[j + t]).powi(2)).sum();
    }

    let mut running = 0.0;
    cmnd[0] = 1.0;

    for t in 1..=max_tau {
        running += d[t];
        cmnd[t] = if running > 0.0 {
            d[t] * t as f32 / running
        } else {
            1.0
        };
    }

    for t in min_tau..max_tau {
        if cmnd[t] < threshold && cmnd[t] <= cmnd[t + 1] {
            let a = cmnd[t - 1];
            let b = cmnd[t];
            let c = cmnd[t + 1];
            let denom = a - 2.0 * b + c;
            let delta = if denom.abs() > 1e-12 {
                0.5 * (a - c) / denom
            } else {
                0.0
            };
            let tau = t as f32 + delta;
            let freq_hz = sample_rate as f32 / tau;
            let clarity = (1.0 - cmnd[t]).clamp(0.0, 1.0);
            return Some(PitchEstimate { freq_hz, clarity });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, sr: u32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| 0.5 * (E * (2.0 * std::f32::consts::PI * freq * i as f32 / sr as f32)).sin())
            .collect()
    }

    #[test]
    fn test_yin_pitch() {
        let freqs = vec![82.407, 110.0, 146.832, 195.998, 246.942, 329.628, 440.0];
        let sr = 48000;
        let n = 4096;
        let threshold = 0.15;

        for &freq in &freqs {
            let samples = sine(freq, sr, n);
            let est = yin_pitch(&samples, sr, threshold);
            assert!(est.is_some());
            let cent_error = 1200.0 * (est.unwrap().freq_hz / freq).ln2().abs();
            assert!(cent_error < 1.0);
        }

        let silence = vec![0.0; n];
        assert!(yin_pitch(&silence, sr, threshold).is_none());

        let too_short = vec![0.0; 64];
        assert!(yin_pitch(&too_short, sr, threshold).is_none());

        let pseudo_noise = {
            let mut samples = sine(110.0, sr, n);
            for i in 0..n {
                samples[i] += 0.01
                    * (123456789 * i as u64)
                        .wrapping_mul(123456789)
                        .wrapping_mul(123456789) as f32
                    / 2_147_483_648.0
                    * 2.0
                    - 1.0;
            }
            samples
        };
        let est = yin_pitch(&pseudo_noise, sr, threshold);
        assert!(est.is_some());
        let cent_error = 1200.0 * (est.unwrap().freq_hz / 110.0).ln2().abs();
        assert!(cent_error < 2.0);
    }
}
