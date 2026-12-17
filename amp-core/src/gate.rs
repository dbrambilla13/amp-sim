//! Noise gate for the In block: mutes the guitar between notes, so the hiss and hum that the
//! amp's gain lifts are not heard when nothing is played. Off by default.
//!
//! A peak follower on the guitar opens the gate above the threshold and closes it
//! [`HYSTERESIS_DB`] below, after [`HOLD_MS`]; the gain then fades out over the release time.
//! Opening is fast ([`ATTACK_MS`]) so the attack of the note goes through.

/// How far below the threshold the gate closes, so a note dying around it does not chatter.
pub const HYSTERESIS_DB: f32 = 6.0;
/// The level follower's fall time.
const DETECT_RELEASE_MS: f32 = 20.0;
/// How long the level must stay low before the gate starts to close.
pub const HOLD_MS: f32 = 40.0;
/// Fade in when the gate opens.
pub const ATTACK_MS: f32 = 0.5;
/// Threshold range, in dBFS at the plugin's input.
pub const THRESHOLD_DB_RANGE: (f32, f32) = (-90.0, -20.0);
pub const DEFAULT_THRESHOLD_DB: f32 = -60.0;
/// Release range: how long the gate takes to close.
pub const RELEASE_MS_RANGE: (f32, f32) = (5.0, 500.0);
pub const DEFAULT_RELEASE_MS: f32 = 80.0;

/// The gate's controls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateControls {
    pub on: bool,
    pub threshold_db: f32,
    pub release_ms: f32,
}

impl Default for GateControls {
    fn default() -> Self {
        Self {
            on: false,
            threshold_db: DEFAULT_THRESHOLD_DB,
            release_ms: DEFAULT_RELEASE_MS,
        }
    }
}

impl GateControls {
    pub fn clamped(self) -> Self {
        Self {
            on: self.on,
            threshold_db: self
                .threshold_db
                .clamp(THRESHOLD_DB_RANGE.0, THRESHOLD_DB_RANGE.1),
            release_ms: self
                .release_ms
                .clamp(RELEASE_MS_RANGE.0, RELEASE_MS_RANGE.1),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NoiseGate {
    sample_rate: f32,
    controls: GateControls,
    level: f32,
    detect_fall: f32,
    open: bool,
    hold_left: u32,
    hold: u32,
    gain: f32,
    attack: f32,
    release: f32,
}

/// One-pole coefficient for a time constant of `ms` at `sample_rate`.
fn coefficient(ms: f32, sample_rate: f32) -> f32 {
    (-1.0 / (ms * 0.001 * sample_rate).max(1.0)).exp()
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

impl NoiseGate {
    pub fn new(sample_rate: f32) -> Self {
        let mut gate = Self {
            sample_rate,
            controls: GateControls::default(),
            level: 0.0,
            detect_fall: 0.0,
            open: true,
            hold_left: 0,
            hold: 0,
            gain: 1.0,
            attack: 0.0,
            release: 0.0,
        };
        gate.set_sample_rate(sample_rate);
        gate
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.detect_fall = coefficient(DETECT_RELEASE_MS, sample_rate);
        self.hold = (HOLD_MS * 0.001 * sample_rate) as u32;
        self.attack = coefficient(ATTACK_MS, sample_rate);
        self.release = coefficient(self.controls.release_ms, sample_rate);
    }

    pub fn set_controls(&mut self, controls: GateControls) {
        let controls = controls.clamped();
        if controls.release_ms != self.controls.release_ms {
            self.release = coefficient(controls.release_ms, self.sample_rate);
        }
        self.controls = controls;
    }

    pub fn controls(&self) -> GateControls {
        self.controls
    }

    pub fn reset(&mut self) {
        self.level = 0.0;
        self.open = true;
        self.hold_left = 0;
        self.gain = 1.0;
    }

    /// Process a block in place. Real-time safe. Off, the gate fades fully open and stays
    /// out of the way.
    pub fn process(&mut self, block: &mut [f32]) {
        let open_at = db_to_gain(self.controls.threshold_db);
        let close_at = db_to_gain(self.controls.threshold_db - HYSTERESIS_DB);
        let on = self.controls.on;
        for sample in block.iter_mut() {
            let x = sample.abs();
            self.level = if x > self.level {
                x
            } else {
                x + (self.level - x) * self.detect_fall
            };
            if !on || self.level >= open_at {
                self.open = true;
                self.hold_left = self.hold;
            } else if self.level < close_at {
                if self.hold_left > 0 {
                    self.hold_left -= 1;
                } else {
                    self.open = false;
                }
            }
            let (target, k) = if self.open {
                (1.0, self.attack)
            } else {
                (0.0, self.release)
            };
            self.gain = target + (self.gain - target) * k;
            *sample *= self.gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn tone(amplitude: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| amplitude * (i as f32 * 440.0 * std::f32::consts::TAU / SR).sin())
            .collect()
    }

    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0.0, |m, v| m.max(v.abs()))
    }

    #[test]
    fn off_passes_everything() {
        let mut gate = NoiseGate::new(SR);
        let mut x = tone(1e-4, 4800);
        let dry = x.clone();
        gate.process(&mut x);
        assert_eq!(x, dry);
    }

    #[test]
    fn mutes_hiss_below_the_threshold_and_passes_notes() {
        let mut gate = NoiseGate::new(SR);
        gate.set_controls(GateControls {
            on: true,
            threshold_db: -50.0,
            release_ms: 20.0,
        });
        // Hiss at -70 dBFS for half a second: gone at the end.
        let mut hiss = tone(db_to_gain(-70.0), 24_000);
        gate.process(&mut hiss);
        assert!(peak(&hiss[20_000..]) < db_to_gain(-110.0));
        // A note at -20 dBFS: through within a millisecond or two.
        let mut note = tone(0.1, 4800);
        gate.process(&mut note);
        assert!(peak(&note[200..]) > 0.099);
    }

    #[test]
    fn holds_and_does_not_chatter_between_threshold_and_hysteresis() {
        let mut gate = NoiseGate::new(SR);
        gate.set_controls(GateControls {
            on: true,
            threshold_db: -40.0,
            release_ms: 20.0,
        });
        let mut note = tone(db_to_gain(-30.0), 4800);
        gate.process(&mut note);
        // Decays to -43 dBFS: under the threshold but over the closing point. Stays open.
        let mut tail = tone(db_to_gain(-43.0), 24_000);
        gate.process(&mut tail);
        assert!(peak(&tail[20_000..]) > db_to_gain(-43.5));
    }

    #[test]
    fn controls_are_clamped() {
        let c = GateControls {
            on: true,
            threshold_db: 0.0,
            release_ms: 0.0,
        }
        .clamped();
        assert_eq!(c.threshold_db, THRESHOLD_DB_RANGE.1);
        assert_eq!(c.release_ms, RELEASE_MS_RANGE.0);
    }
}
