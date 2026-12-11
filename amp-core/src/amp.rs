use crate::{Controls, Factor, Oversampler, Smoothed};

const SMOOTHING_MS: f32 = 20.0;
/// Longest slice the oversampler handles at once; longer blocks are split.
const MAX_CHUNK: usize = 256;

/// The whole amplifier: one instance per mono signal.
///
/// Today the signal only goes through the oversampler and the output level: the stages listed
/// in `docs/DESIGN.md` are added one at a time behind this same interface, so the CLI and the
/// plugin do not change. Nonlinear stages run at the oversampled rate.
pub struct Amp {
    sample_rate: f32,
    controls: Controls,
    oversampler: Oversampler,
    output_gain: Smoothed,
}

impl Amp {
    pub fn new(sample_rate: f32) -> Self {
        let controls = Controls::default();
        let mut amp = Self {
            sample_rate,
            controls,
            oversampler: Oversampler::new(Factor::default(), MAX_CHUNK),
            output_gain: Smoothed::new(db_to_gain(controls.output_db), SMOOTHING_MS, sample_rate),
        };
        amp.set_sample_rate(sample_rate);
        amp
    }

    /// Call outside the audio thread: later stages size their buffers here.
    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        assert!(sample_rate > 0.0, "sample rate must be positive");
        self.sample_rate = sample_rate;
        self.output_gain.set_time(SMOOTHING_MS, sample_rate);
        self.reset();
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Rate at which the nonlinear stages run.
    pub fn internal_rate(&self) -> f32 {
        self.sample_rate * self.oversampler.factor().ratio() as f32
    }

    pub fn oversampling(&self) -> Factor {
        self.oversampler.factor()
    }

    /// Real-time safe, but clears the filter state: change it while silent.
    pub fn set_oversampling(&mut self, factor: Factor) {
        self.oversampler.set_factor(factor);
    }

    pub fn controls(&self) -> Controls {
        self.controls
    }

    /// Takes effect smoothly over the next few milliseconds. Real-time safe.
    pub fn set_controls(&mut self, controls: Controls) {
        let controls = controls.clamped();
        self.controls = controls;
        self.output_gain.set_target(db_to_gain(controls.output_db));
    }

    /// Clear all internal state (on transport stop or a new file). Real-time safe.
    pub fn reset(&mut self) {
        self.oversampler.reset();
        self.output_gain.snap();
    }

    /// Process a block in place. Real-time safe.
    pub fn process(&mut self, block: &mut [f32]) {
        self.oversampler.process(block, |_high_rate| {
            // Preamp, power amp and supply stages go here (docs/DESIGN.md, plan steps 3–7).
        });
        for sample in block {
            *sample *= self.output_gain.next_value();
        }
    }
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_by_default() {
        let mut amp = Amp::new(48_000.0);
        let mut block = vec![0.25f32; 4_800];
        amp.process(&mut block);
        // DC passes the half-band filters at unity once they settle.
        assert!(block[4_000..].iter().all(|&s| (s - 0.25).abs() < 1e-4));
    }

    #[test]
    fn oversamples_by_default() {
        let amp = Amp::new(48_000.0);
        assert_eq!(amp.oversampling(), Factor::X4);
        assert_eq!(amp.internal_rate(), 192_000.0);
    }

    #[test]
    fn output_level_settles() {
        let mut amp = Amp::new(48_000.0);
        amp.set_controls(Controls {
            output_db: -6.0,
            ..Controls::default()
        });
        amp.set_oversampling(Factor::X1);
        let mut block = vec![1.0f32; 48_000];
        amp.process(&mut block);
        let last = *block.last().unwrap();
        assert!((last - db_to_gain(-6.0)).abs() < 1e-3, "{last}");
        assert!(block[0] > 0.99, "level must not jump: {}", block[0]);
    }

    #[test]
    fn silence_stays_silent() {
        let mut amp = Amp::new(44_100.0);
        let mut block = [0.0f32; 256];
        amp.process(&mut block);
        assert!(block.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn controls_are_clamped() {
        let mut amp = Amp::new(48_000.0);
        amp.set_controls(Controls {
            gain: 3.0,
            bass: f32::NAN,
            ..Controls::default()
        });
        assert_eq!(amp.controls().gain, 1.0);
        assert_eq!(amp.controls().bass, 0.5);
    }
}
