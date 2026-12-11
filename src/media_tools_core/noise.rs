//! Seeded noise designed for Polymath; bounded state, no devices or dependencies.
use super::{GENERATOR_SAMPLE_RATE, cancelled};
use serde::Serialize;
use std::f64::consts::TAU;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum NoiseColor {
    White,
    Pink,
    Brown,
}

struct Pole {
    alpha: f64,
    weight: f64,
    value: f64,
}

pub(super) struct NoiseSignal {
    state: u64,
    poles: Vec<Pole>,
    scale: f64,
}

impl NoiseSignal {
    pub(super) fn new(color: NoiseColor, seed: u64, cancel: &AtomicBool) -> Result<Self, String> {
        let count = match color {
            NoiseColor::White => 0,
            NoiseColor::Pink => 12,
            NoiseColor::Brown => 1,
        };
        let poles: Vec<_> = (0..count)
            .map(|index| {
                let cutoff = 10.0 * 2f64.powi(index);
                Pole {
                    alpha: (-TAU * cutoff / f64::from(GENERATOR_SAMPLE_RATE)).exp(),
                    weight: if color == NoiseColor::Pink {
                        1.0 / cutoff.sqrt()
                    } else {
                        1.0
                    },
                    value: 0.0,
                }
            })
            .collect();
        // Each pole has its own independent uniform excitation. The variance
        // of y[n]=a*y[n-1]+(1-a)*x[n] is Var(x)*(1-a)/(1+a).
        let variance = if poles.is_empty() {
            1.0 / 3.0
        } else {
            poles
                .iter()
                .map(|p| p.weight * p.weight * (1.0 - p.alpha) / (3.0 * (1.0 + p.alpha)))
                .sum::<f64>()
        };
        let mut signal = Self {
            state: seed,
            poles,
            scale: 0.16 / variance.sqrt(),
        };
        // A fixed warm-up, independent of requested duration, ensures previews
        // reproduce the prefix of a full recording and avoid filter startup.
        for frame in 0..GENERATOR_SAMPLE_RATE {
            if frame % 4096 == 0 {
                cancelled(cancel)?;
            }
            signal.sample();
        }
        Ok(signal)
    }

    pub(super) fn sample(&mut self) -> f64 {
        if self.poles.is_empty() {
            return uniform(&mut self.state) * self.scale;
        }
        let mut sum = 0.0;
        for pole in &mut self.poles {
            let x = uniform(&mut self.state);
            pole.value = pole.alpha * pole.value + (1.0 - pole.alpha) * x;
            sum += pole.weight * pole.value;
        }
        sum * self.scale
    }
}

// SplitMix64's bijective mixing and wrapping counter accept every u64 seed.
// This is reproducible synthesis, not a cryptographic random-number service.
fn uniform(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^= value >> 31;
    (value >> 11) as f64 * (2.0 / 9_007_199_254_740_992.0) - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_seed_replays_each_color_and_changes_the_signal() {
        let cancel = AtomicBool::new(false);
        for color in [NoiseColor::White, NoiseColor::Pink, NoiseColor::Brown] {
            let mut a = NoiseSignal::new(color, 0, &cancel).unwrap();
            let mut b = NoiseSignal::new(color, 0, &cancel).unwrap();
            let mut c = NoiseSignal::new(color, u64::MAX, &cancel).unwrap();
            let mut differs = false;
            for _ in 0..8192 {
                let sample = a.sample();
                assert!(sample.is_finite());
                assert_eq!(sample, b.sample());
                differs |= sample != c.sample();
            }
            assert!(differs);
        }
    }

    #[test]
    fn cancelled_noise_warmup_returns_without_synthesis() {
        assert!(NoiseSignal::new(NoiseColor::Pink, 1, &AtomicBool::new(true)).is_err());
    }
}
