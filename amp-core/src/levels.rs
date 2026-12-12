//! Automatic Input level: the Input gain from a few seconds of playing. Works on blocks and
//! allocates nothing, so it runs on the audio thread.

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
}
