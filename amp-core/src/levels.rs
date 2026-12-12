//! Automatic levels around the amp: the Input gain from a few seconds of playing, and an output
//! gain that keeps the result as loud as the dry guitar.
//!
//! Both work on blocks and allocate nothing, so they run on the audio thread.

use crate::amp::FULL_SCALE_VOLTS;

/// How long the calibration listens.
pub const CALIBRATION_SECONDS: f32 = 6.0;
/// The strongest peak of the calibration lands here at the amp's input, in volts: a hard strum
/// on humbuckers.
pub const CALIBRATION_TARGET_VOLTS: f64 = 1.0;
/// Range of the Input gain the calibration may choose, in dB (the plugin's parameter range).
pub const INPUT_DB_RANGE: (f32, f32) = (-12.0, 30.0);
/// Below this peak (about −60 dBFS) the calibration heard nothing.
const SILENT_PEAK: f32 = 1e-3;

/// What a finished calibration found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Calibration {
    /// The Input gain, in dB, that brings the strongest peak to [`CALIBRATION_TARGET_VOLTS`].
    InputDb(f32),
    /// Nothing came in.
    Silent,
}

/// Listens to the raw input (before the Input gain) for [`CALIBRATION_SECONDS`] and proposes
/// the Input gain.
#[derive(Debug, Default)]
pub struct InputCalibrator {
    left: usize,
    total: usize,
    peak: f32,
}

impl InputCalibrator {
    pub fn start(&mut self, sample_rate: f32) {
        self.total = (CALIBRATION_SECONDS * sample_rate) as usize;
        self.left = self.total;
        self.peak = 0.0;
    }

    pub fn cancel(&mut self) {
        self.left = 0;
    }

    pub fn is_running(&self) -> bool {
        self.left > 0
    }

    /// Fraction of the listening time gone, `0..=1`.
    pub fn progress(&self) -> f32 {
        if self.total == 0 {
            return 1.0;
        }
        1.0 - self.left as f32 / self.total as f32
    }

    /// Feed raw input; returns the result on the block that completes the listening time.
    pub fn feed(&mut self, raw: &[f32]) -> Option<Calibration> {
        if self.left == 0 {
            return None;
        }
        let n = raw.len().min(self.left);
        self.peak = raw[..n].iter().fold(self.peak, |m, v| m.max(v.abs()));
        self.left -= n;
        if self.left > 0 {
            return None;
        }
        Some(calibration_for_peak(self.peak))
    }
}

/// The Input gain that brings `peak` (raw, in full scale) to the target, within the range.
pub fn calibration_for_peak(peak: f32) -> Calibration {
    if peak < SILENT_PEAK {
        return Calibration::Silent;
    }
    let target = (CALIBRATION_TARGET_VOLTS / FULL_SCALE_VOLTS) as f32;
    let db = 20.0 * (target / peak).log10();
    Calibration::InputDb(db.clamp(INPUT_DB_RANGE.0, INPUT_DB_RANGE.1))
}

/// Seconds over which the input and output loudness are averaged.
const AUTO_AVERAGE_SECONDS: f32 = 1.5;
/// Blocks quieter than this at the input (about −54 dBFS RMS) leave the estimate alone, so
/// silence and hum do not pull the gain up.
const AUTO_GATE_MS: f32 = 4e-6;
/// How fast the applied gain may rise, in dB per second.
const AUTO_RISE_DB_PER_S: f32 = 6.0;
/// How fast it may fall, and move when switched off: a sudden loud amp is turned down quickly.
const AUTO_FALL_DB_PER_S: f32 = 24.0;
/// Range of the automatic gain, in dB.
const AUTO_RANGE_DB: f32 = 40.0;
/// Seconds of signal needed before the first estimate.
const AUTO_WARMUP_SECONDS: f32 = 0.3;

/// Output gain that follows the dry guitar's loudness (RMS), so that the amp comes out at unity
/// with what goes in: louder playing comes out louder, and turning Gain or Master up does not.
/// The average is slow and the gain moves slowly, so it does not pump.
#[derive(Debug)]
pub struct AutoOutput {
    sample_rate: f32,
    in_ms: f32,
    out_ms: f32,
    /// Seconds of gated signal heard so far, up to the warm-up.
    heard: f32,
    pending_in: f32,
    /// The gain being applied, in dB.
    gain_db: f32,
}

impl AutoOutput {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            in_ms: 0.0,
            out_ms: 0.0,
            heard: 0.0,
            pending_in: 0.0,
            gain_db: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.sample_rate);
    }

    /// Call with the raw block before the amp overwrites it.
    pub fn measure_input(&mut self, raw: &[f32]) {
        self.pending_in = mean_square(raw);
    }

    /// The gain being applied, in dB (0 while off).
    pub fn gain_db(&self) -> f32 {
        self.gain_db
    }

    /// Measures the processed block and, when `on`, applies the gain to it (sliding from the
    /// previous block's gain). Off, the gain slides back to 0 dB.
    ///
    /// `trim_db` is an output trim already applied to the block: the gain aims at unity plus
    /// the trim, so the trim still works with the automatic gain on.
    pub fn process(&mut self, block: &mut [f32], on: bool, trim_db: f32) {
        let n = block.len();
        if n == 0 {
            return;
        }
        let secs = n as f32 / self.sample_rate;
        let in_ms = self.pending_in;
        if in_ms > AUTO_GATE_MS {
            let out_ms = mean_square(block);
            let a = 1.0 - (-secs / AUTO_AVERAGE_SECONDS).exp();
            if self.heard == 0.0 {
                self.in_ms = in_ms;
                self.out_ms = out_ms;
            } else {
                self.in_ms += a * (in_ms - self.in_ms);
                self.out_ms += a * (out_ms - self.out_ms);
            }
            self.heard = (self.heard + secs).min(AUTO_WARMUP_SECONDS);
        }
        let target = if on && self.heard >= AUTO_WARMUP_SECONDS && self.out_ms > 0.0 {
            (10.0 * (self.in_ms / self.out_ms).log10() + trim_db)
                .clamp(-AUTO_RANGE_DB, AUTO_RANGE_DB)
        } else if on {
            self.gain_db
        } else {
            0.0
        };
        let rise = if on {
            AUTO_RISE_DB_PER_S
        } else {
            AUTO_FALL_DB_PER_S
        };
        let next =
            self.gain_db + (target - self.gain_db).clamp(-AUTO_FALL_DB_PER_S * secs, rise * secs);
        let (from, to) = (db_to_gain(self.gain_db), db_to_gain(next));
        if from != 1.0 || to != 1.0 {
            for (i, s) in block.iter_mut().enumerate() {
                *s *= from + (to - from) * (i + 1) as f32 / n as f32;
            }
        }
        self.gain_db = next;
    }
}

fn mean_square(x: &[f32]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibration_brings_the_peak_to_one_volt() {
        let sr = 48_000.0;
        let mut c = InputCalibrator::default();
        c.start(sr);
        let block: Vec<f32> = (0..480).map(|i| 0.25 * (i as f32 * 0.1).sin()).collect();
        let mut result = None;
        while result.is_none() {
            result = c.feed(&block);
        }
        let Some(Calibration::InputDb(db)) = result else {
            panic!("{result:?}");
        };
        assert!((db - 12.04).abs() < 0.1, "{db}");
        assert!(!c.is_running());
        assert_eq!(c.feed(&block), None);
    }

    #[test]
    fn calibration_reports_silence_and_clamps() {
        assert_eq!(calibration_for_peak(1e-5), Calibration::Silent);
        assert_eq!(calibration_for_peak(0.002), Calibration::InputDb(30.0));
        assert_eq!(calibration_for_peak(1.0), Calibration::InputDb(0.0));
    }

    #[test]
    fn auto_output_reaches_unity() {
        let sr = 48_000.0;
        let mut auto = AutoOutput::new(sr);
        let dry: Vec<f32> = (0..256).map(|i| 0.1 * (i as f32 * 0.2).sin()).collect();
        let mut last = vec![];
        for _ in 0..(sr as usize * 12 / 256) {
            auto.measure_input(&dry);
            // An amp 20 dB louder than the guitar.
            let mut out: Vec<f32> = dry.iter().map(|v| v * 10.0).collect();
            auto.process(&mut out, true, 0.0);
            last = out;
        }
        assert!((auto.gain_db() + 20.0).abs() < 0.1, "{}", auto.gain_db());
        let ratio = mean_square(&last) / mean_square(&dry);
        assert!((10.0 * ratio.log10()).abs() < 0.2, "{ratio}");
    }

    #[test]
    fn auto_output_keeps_the_trim() {
        let sr = 48_000.0;
        let mut auto = AutoOutput::new(sr);
        let dry: Vec<f32> = (0..256).map(|i| 0.1 * (i as f32 * 0.2).sin()).collect();
        let trim = db_to_gain(-6.0);
        let mut last = vec![];
        for _ in 0..(sr as usize * 12 / 256) {
            auto.measure_input(&dry);
            let mut out: Vec<f32> = dry.iter().map(|v| v * 10.0 * trim).collect();
            auto.process(&mut out, true, -6.0);
            last = out;
        }
        let ratio = mean_square(&last) / mean_square(&dry);
        assert!((10.0 * ratio.log10() + 6.0).abs() < 0.2, "{ratio}");
    }

    #[test]
    fn auto_output_ignores_silence_and_turns_off_smoothly() {
        let sr = 48_000.0;
        let mut auto = AutoOutput::new(sr);
        let dry: Vec<f32> = (0..256).map(|i| 0.1 * (i as f32 * 0.2).sin()).collect();
        for _ in 0..(sr as usize * 12 / 256) {
            auto.measure_input(&dry);
            let mut out: Vec<f32> = dry.iter().map(|v| v * 10.0).collect();
            auto.process(&mut out, true, 0.0);
        }
        let settled = auto.gain_db();
        // Silence in, hum out: the gain stays where it was.
        for _ in 0..(sr as usize * 4 / 256) {
            auto.measure_input(&[0.0; 256]);
            let mut out = [1e-4f32; 256];
            auto.process(&mut out, true, 0.0);
        }
        assert!((auto.gain_db() - settled).abs() < 1e-3);
        // Off: one block moves at most the fall rate.
        auto.measure_input(&dry);
        let mut out = dry.clone();
        auto.process(&mut out, false, 0.0);
        let step = AUTO_FALL_DB_PER_S * 256.0 / sr;
        assert!((auto.gain_db() - (settled + step)).abs() < 1e-3);
    }
}
