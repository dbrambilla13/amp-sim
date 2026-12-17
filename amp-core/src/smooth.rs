/// A one-pole parameter smoother, so that turning a knob never clicks.
#[derive(Debug, Clone, Copy)]
pub struct Smoothed {
    current: f32,
    target: f32,
    coeff: f32,
}

impl Smoothed {
    /// `time_ms` is the time to cover about 63% of a step.
    pub fn new(value: f32, time_ms: f32, sample_rate: f32) -> Self {
        let mut s = Self {
            current: value,
            target: value,
            coeff: 0.0,
        };
        s.set_time(time_ms, sample_rate);
        s
    }

    pub fn set_time(&mut self, time_ms: f32, sample_rate: f32) {
        let samples = time_ms * 1e-3 * sample_rate;
        self.coeff = if samples > 0.0 {
            (-1.0 / samples).exp()
        } else {
            0.0
        };
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Jump to the target at once (on reset, not while playing).
    pub fn snap(&mut self) {
        self.current = self.target;
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// The value last returned by [`Smoothed::next_value`].
    pub fn current(&self) -> f32 {
        self.current
    }

    #[inline]
    pub fn next_value(&mut self) -> f32 {
        self.current = self.target + (self.current - self.target) * self.coeff;
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaches_target() {
        let mut s = Smoothed::new(0.0, 10.0, 48_000.0);
        s.set_target(1.0);
        let mut v = 0.0;
        for _ in 0..48_000 / 10 {
            v = s.next_value();
        }
        assert!((v - 1.0).abs() < 1e-3, "{v}");
    }

    #[test]
    fn moves_gradually() {
        let mut s = Smoothed::new(0.0, 10.0, 48_000.0);
        s.set_target(1.0);
        let first = s.next_value();
        assert!(first > 0.0 && first < 0.01, "{first}");
    }

    #[test]
    fn zero_time_is_immediate() {
        let mut s = Smoothed::new(0.0, 0.0, 48_000.0);
        s.set_target(1.0);
        assert_eq!(s.next_value(), 1.0);
    }
}
