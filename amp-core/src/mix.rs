//! Where parallel paths meet: each path's level and, on the way to Out, its place between left
//! and right.

use crate::smooth::Smoothed;

const SMOOTHING_MS: f32 = 20.0;

/// Range of a path's level, in dB.
pub const LEVEL_DB_RANGE: (f32, f32) = (-30.0, 6.0);

/// A path's level and pan. Pan is -1 (left) to 1 (right).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathControls {
    pub level_db: f32,
    pub pan: f32,
}

impl Default for PathControls {
    fn default() -> Self {
        Self {
            level_db: 0.0,
            pan: 0.0,
        }
    }
}

/// Left and right gains for `pan`, at constant power: the centre is -3 dB each side, so a
/// path keeps its loudness as it moves.
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

/// One path's fader: its level and pan, smoothed.
pub struct Fader {
    /// Linear gains: the mono level, left, right.
    level: Smoothed,
    left: Smoothed,
    right: Smoothed,
}

impl Fader {
    pub fn new(sample_rate: f32) -> Self {
        let mut fader = Self {
            level: Smoothed::new(1.0, SMOOTHING_MS, sample_rate),
            left: Smoothed::new(1.0, SMOOTHING_MS, sample_rate),
            right: Smoothed::new(1.0, SMOOTHING_MS, sample_rate),
        };
        fader.set_controls(PathControls::default());
        fader.reset();
        fader
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        for s in [&mut self.level, &mut self.left, &mut self.right] {
            s.set_time(SMOOTHING_MS, sample_rate);
        }
    }

    /// Real-time safe. The centre leaves each side at unity, so one path in the middle comes
    /// out as it went in.
    pub fn set_controls(&mut self, controls: PathControls) {
        let (lo, hi) = LEVEL_DB_RANGE;
        let gain = 10f32.powf(controls.level_db.clamp(lo, hi) / 20.0);
        let (l, r) = pan_gains(controls.pan);
        let centre = std::f32::consts::SQRT_2;
        self.level.set_target(gain);
        self.left.set_target(gain * l * centre);
        self.right.set_target(gain * r * centre);
    }

    pub fn reset(&mut self) {
        for s in [&mut self.level, &mut self.left, &mut self.right] {
            s.snap();
        }
    }

    /// Add `path` at its level into `into` (a merge before the end, in mono).
    pub fn add_mono(&mut self, path: &[f32], into: &mut [f32]) {
        for (o, &x) in into.iter_mut().zip(path) {
            *o += x * self.level.next_value();
        }
    }

    /// Add `path` at its level and pan into `left` and `right`.
    pub fn add_stereo(&mut self, path: &[f32], left: &mut [f32], right: &mut [f32]) {
        for ((l, r), &x) in left.iter_mut().zip(right.iter_mut()).zip(path) {
            *l += x * self.left.next_value();
            *r += x * self.right.next_value();
        }
    }

    /// Scale a stereo pair in place by the level, and set its balance by the pan.
    pub fn scale_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            *l *= self.left.next_value();
            *r *= self.right.next_value();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centre_is_unity_and_the_sides_are_one_channel() {
        let mut fader = Fader::new(48_000.0);
        let x = [0.5f32; 64];
        let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
        fader.add_stereo(&x, &mut l, &mut r);
        assert!((l[63] - 0.5).abs() < 1e-5 && (r[63] - 0.5).abs() < 1e-5);

        fader.set_controls(PathControls {
            level_db: 0.0,
            pan: -1.0,
        });
        fader.reset();
        let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
        fader.add_stereo(&x, &mut l, &mut r);
        assert!(r[63].abs() < 1e-5);
        assert!((l[63] - 0.5 * std::f32::consts::SQRT_2).abs() < 1e-4);
    }

    #[test]
    fn level_scales_a_mono_merge() {
        let mut fader = Fader::new(48_000.0);
        fader.set_controls(PathControls {
            level_db: -6.0,
            pan: 0.7,
        });
        fader.reset();
        let mut into = [0.0f32; 8];
        fader.add_mono(&[1.0; 8], &mut into);
        assert!((into[7] - 0.501).abs() < 1e-3, "{}", into[7]);
    }
}
