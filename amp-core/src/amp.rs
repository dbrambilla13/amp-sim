use crate::{Controls, Factor, Oversampler, Smoothed, StageValues, TriodeStage};

const SMOOTHING_MS: f32 = 20.0;
/// Longest slice the oversampler handles at once; longer blocks are split.
const MAX_CHUNK: usize = 256;
/// Input level convention: a sample of 1.0 is 1 V at the amp's input jack. A hard strum on
/// single coils peaks around 0.3–0.5 V, on humbuckers around 1 V.
pub const FULL_SCALE_VOLTS: f64 = 1.0;
/// Plate swing that maps to a sample of 1.0 on the way out, until the power amp exists.
const OUTPUT_REF_VOLTS: f64 = 250.0;
/// High-pass on the output, to remove the DC that bias shift leaves behind.
const DC_BLOCK_HZ: f64 = 5.0;

/// The first stage takes the guitar directly: no coupling capacitor in practice, so a large one.
const FIRST_STAGE: StageValues = StageValues {
    cin: 1e-6,
    ..StageValues::ECC83_PREAMP
};

/// The whole amplifier: one instance per mono signal.
///
/// Today: two cascaded 12AX7 stages with the Gain pot between them, the same for every
/// archetype, then the output level. Tone stacks, the power amp and the supply come next
/// (`docs/DESIGN.md`, plan); each is added behind this same interface, so the CLI and the plugin
/// do not change. The nonlinear stages run at the oversampled rate.
pub struct Amp {
    sample_rate: f32,
    controls: Controls,
    oversampler: Oversampler,
    v1: TriodeStage,
    v2: TriodeStage,
    gain: Smoothed,
    dc_block: DcBlock,
    output_gain: Smoothed,
}

impl Amp {
    pub fn new(sample_rate: f32) -> Self {
        let controls = Controls::default();
        let mut amp = Self {
            sample_rate,
            controls,
            oversampler: Oversampler::new(Factor::default(), MAX_CHUNK),
            v1: TriodeStage::new(FIRST_STAGE, sample_rate as f64 * 4.0),
            v2: TriodeStage::new(StageValues::ECC83_PREAMP, sample_rate as f64 * 4.0),
            gain: Smoothed::new(gain_taper(controls.gain), SMOOTHING_MS, sample_rate * 4.0),
            dc_block: DcBlock::default(),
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
        self.configure_internal_rate();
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
        if factor != self.oversampler.factor() {
            self.oversampler.set_factor(factor);
            self.configure_internal_rate();
            self.reset();
        }
    }

    fn configure_internal_rate(&mut self) {
        let rate = self.internal_rate();
        self.v1.set_sample_rate(rate as f64);
        self.v2.set_sample_rate(rate as f64);
        self.gain.set_time(SMOOTHING_MS, rate);
        self.dc_block.set(DC_BLOCK_HZ, self.sample_rate as f64);
    }

    pub fn controls(&self) -> Controls {
        self.controls
    }

    /// Takes effect smoothly over the next few milliseconds. Real-time safe.
    pub fn set_controls(&mut self, controls: Controls) {
        let controls = controls.clamped();
        self.controls = controls;
        self.gain.set_target(gain_taper(controls.gain));
        self.output_gain.set_target(db_to_gain(controls.output_db));
    }

    /// Clear all internal state (on transport stop or a new file). Real-time safe.
    pub fn reset(&mut self) {
        self.oversampler.reset();
        self.v1.reset();
        self.v2.reset();
        self.gain.snap();
        self.dc_block.reset();
        self.output_gain.snap();
    }

    /// Process a block in place. Real-time safe.
    pub fn process(&mut self, block: &mut [f32]) {
        let Self {
            oversampler,
            v1,
            v2,
            gain,
            ..
        } = self;
        oversampler.process(block, |high_rate| {
            for sample in high_rate {
                let vin = *sample as f64 * FULL_SCALE_VOLTS;
                let a = v1.process(vin);
                let b = v2.process(a * gain.next_value() as f64);
                *sample = (b / OUTPUT_REF_VOLTS) as f32;
            }
        });
        for sample in block {
            let x = self.dc_block.process(*sample as f64) as f32;
            *sample = x * self.output_gain.next_value();
        }
    }
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// An audio-taper pot as a voltage divider: about -21 dB at noon, 0 dB at 10, silence at 0.
fn gain_taper(knob: f32) -> f32 {
    (100f32.powf(knob) - 1.0) / 99.0
}

/// One-pole DC blocker.
#[derive(Default)]
struct DcBlock {
    r: f64,
    x1: f64,
    y1: f64,
}

impl DcBlock {
    fn set(&mut self, hz: f64, sample_rate: f64) {
        self.r = (-std::f64::consts::TAU * hz / sample_rate).exp();
    }

    fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn sine(freq: f32, amp: f32, secs: f32, sr: f32) -> Vec<f32> {
        (0..(secs * sr) as usize)
            .map(|i| amp * (TAU * freq * i as f32 / sr).sin())
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn oversamples_by_default() {
        let amp = Amp::new(48_000.0);
        assert_eq!(amp.oversampling(), Factor::X4);
        assert_eq!(amp.internal_rate(), 192_000.0);
    }

    #[test]
    fn silence_stays_silent() {
        let mut amp = Amp::new(44_100.0);
        let mut block = vec![0.0f32; 4_410];
        amp.process(&mut block);
        assert!(block.iter().all(|&s| s.abs() < 1e-6), "{:?}", &block[..8]);
    }

    #[test]
    fn gain_knob_raises_the_level_and_saturates() {
        let render = |gain: f32| {
            let mut amp = Amp::new(48_000.0);
            amp.set_controls(Controls {
                gain,
                ..Controls::default()
            });
            amp.reset();
            let mut x = sine(220.0, 0.3, 0.5, 48_000.0);
            amp.process(&mut x);
            rms(&x[12_000..])
        };
        let (low, mid, high) = (render(0.1), render(0.5), render(1.0));
        assert!(low < mid && mid < high, "{low} {mid} {high}");
        // Saturation: ten times the drive (40 dB on the pot) gives far less than 40 dB more.
        assert!(20.0 * (high / mid).log10() < 15.0, "{mid} {high}");
    }

    #[test]
    fn output_level_settles_without_jumping() {
        let mut amp = Amp::new(48_000.0);
        let mut x = sine(220.0, 0.1, 0.5, 48_000.0);
        amp.process(&mut x);
        let before = rms(&x[12_000..]);
        amp.set_controls(Controls {
            output_db: -6.0,
            ..Controls::default()
        });
        let mut y = sine(220.0, 0.1, 0.5, 48_000.0);
        amp.process(&mut y);
        let after = rms(&y[12_000..]);
        assert!(
            (20.0 * (after / before).log10() + 6.0).abs() < 0.2,
            "{before} {after}"
        );
    }

    #[test]
    fn harder_picking_breaks_up_more() {
        // The touch: at the same settings a soft note stays cleaner than a hard one.
        let thd = |amp_in: f32| {
            let mut amp = Amp::new(48_000.0);
            amp.set_controls(Controls {
                gain: 0.4,
                ..Controls::default()
            });
            amp.reset();
            let mut x = sine(200.0, amp_in, 0.5, 48_000.0);
            amp.process(&mut x);
            let tail = &x[12_000..];
            let level = |f: f32| {
                let n = tail.len() as f32;
                let c = 2.0 * (TAU * f / 48_000.0).cos();
                let (mut s1, mut s2) = (0.0f32, 0.0f32);
                for (i, &v) in tail.iter().enumerate() {
                    let w = 0.5 - 0.5 * (TAU * i as f32 / n).cos();
                    let s0 = v * w + c * s1 - s2;
                    s2 = s1;
                    s1 = s0;
                }
                (s1 * s1 + s2 * s2 - c * s1 * s2).sqrt()
            };
            let h: Vec<f32> = (1..=6).map(|k| level(200.0 * k as f32)).collect();
            (h[1..].iter().map(|v| v * v).sum::<f32>()).sqrt() / h[0]
        };
        let soft = thd(0.02);
        let hard = thd(0.5);
        assert!(hard > soft * 5.0, "soft {soft}, hard {hard}");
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

    #[test]
    fn taper_ends() {
        assert_eq!(gain_taper(0.0), 0.0);
        assert!((gain_taper(1.0) - 1.0).abs() < 1e-6);
        assert!((20.0 * gain_taper(0.5).log10() + 20.8).abs() < 0.5);
    }
}
