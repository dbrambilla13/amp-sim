//! An overdrive pedal in front of the amp, inspired by the TS808 (public schematic, typical
//! values).
//!
//! ```text
//!            ┌──── Rdrive (51k + 1M log) ∥ 51 pF ∥ 1N914 × 2 ──────┐
//!            │                                                    │
//!  in ── HP ─┴─ (+) op-amp ───────────────────────────────────────┴── out ── tone ── level
//!                (−) ── 4.7k ── 56 nF ── bias
//! ```
//!
//! The op-amp holds its inverting input at the input voltage, so the current through the
//! 4.7k + 56 nF leg is set by the input alone. That current flows through the feedback
//! network, and the voltage across it is added to the input. The 56 nF makes the drive fall
//! below about 600 Hz, which is the pedal's mid hump and why it tightens the bass of the amp
//! behind it. The diodes limit the added voltage to about ±0.6 V. The input passes clean on top,
//! so the pedal adds clipped mids to a clean copy of the guitar. That is the soft character.
//!
//! The tone stage is approximated by what NAM captures of the real pedal show: a low-pass whose
//! corner the Tone knob moves, from dark to open, then a fixed top pole. The Level pot is close
//! to linear. The op-amp swings at most ±4.5 V on its 9 V supply.

use std::f64::consts::TAU;

/// Thermal voltage at room temperature.
const VT: f64 = 0.02585;
const MAX_ITER: usize = 16;
const TOL: f64 = 1e-9;

/// Component values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverdriveValues {
    /// Resistor and capacitor from the inverting input to the bias.
    pub r_ground: f64,
    pub c_ground: f64,
    /// Fixed resistor in series with the drive pot, the pot, and the capacitor across them.
    pub r_drive: f64,
    pub pot_drive: f64,
    pub c_feedback: f64,
    /// Diode saturation current and emission coefficient (1N914).
    pub diode_is: f64,
    pub diode_n: f64,
    /// Half the op-amp's swing.
    pub rail: f64,
    /// The tone low-pass corner with Tone at 0 and at 10, and how the knob moves between them
    /// (the exponent of a power curve: above 1, most of the change is near the top).
    pub tone_low: f64,
    pub tone_high: f64,
    pub tone_taper: f64,
    /// A fixed low-pass after the tone control.
    pub top_hz: f64,
    /// Coupling high-pass at the input.
    pub input_hp: f64,
    /// Output level at full Level, as a gain.
    pub level_max: f64,
}

impl OverdriveValues {
    /// The schematic's topology. The ground capacitor, the drive pot and the tone and level
    /// values are fitted to nine NAM captures of a real TS9 across its knobs (the schematic has
    /// 47 nF and 500k).
    pub const TS808: Self = Self {
        r_ground: 4.7e3,
        c_ground: 56e-9,
        r_drive: 51e3,
        pot_drive: 1e6,
        c_feedback: 51e-12,
        diode_is: 2.52e-9,
        diode_n: 1.752,
        rail: 4.5,
        tone_low: 850.0,
        tone_high: 2_500.0,
        tone_taper: 2.0,
        top_hz: 18_500.0,
        input_hp: 20.0,
        level_max: 1.15,
    };
}

/// The pedal's knobs, `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverdriveControls {
    pub on: bool,
    pub drive: f32,
    pub tone: f32,
    pub level: f32,
}

impl Default for OverdriveControls {
    fn default() -> Self {
        Self {
            on: false,
            drive: 0.5,
            tone: 0.5,
            level: 0.5,
        }
    }
}

/// One-pole low-pass by the matched-pole method; cheap to retune.
#[derive(Debug, Clone, Copy, Default)]
struct OnePole {
    a: f64,
    y: f64,
}

impl OnePole {
    fn set(&mut self, hz: f64, sample_rate: f64) {
        self.a = 1.0 - (-TAU * hz / sample_rate).exp();
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

pub struct Overdrive {
    v: OverdriveValues,
    t: f64,
    // Ground leg: capacitor voltage and the leg's last current.
    vc: f64,
    ig: f64,
    // Feedback network: the voltage across it and the capacitor's history current.
    vf: f64,
    hf: f64,
    r_feedback: f64,
    input_hp: OnePole,
    tone_lp: OnePole,
    top_lp: OnePole,
    sample_rate: f64,
    level: f64,
}

impl Overdrive {
    pub fn new(values: OverdriveValues, sample_rate: f64) -> Self {
        let mut s = Self {
            v: values,
            t: 1.0 / sample_rate,
            vc: 0.0,
            ig: 0.0,
            vf: 0.0,
            hf: 0.0,
            r_feedback: values.r_drive,
            input_hp: OnePole::default(),
            tone_lp: OnePole::default(),
            top_lp: OnePole::default(),
            sample_rate,
            level: 1.0,
        };
        s.set_sample_rate(sample_rate);
        s
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.t = 1.0 / sample_rate;
        self.sample_rate = sample_rate;
        self.input_hp.set(self.v.input_hp, sample_rate);
        self.tone_lp.set(self.v.tone_low, sample_rate);
        self.top_lp.set(self.v.top_hz, sample_rate);
        self.reset();
    }

    pub fn reset(&mut self) {
        self.vc = 0.0;
        self.ig = 0.0;
        self.vf = 0.0;
        self.hf = 0.0;
        self.input_hp.y = 0.0;
        self.tone_lp.y = 0.0;
        self.top_lp.y = 0.0;
    }

    /// Set the knobs. Cheap: call it every few samples while they move.
    pub fn set_knobs(&mut self, drive: f64, tone: f64, level: f64) {
        // Audio-taper pots: about 10% at noon.
        let audio = |k: f64| (100f64.powf(k.clamp(0.0, 1.0)) - 1.0) / 99.0;
        self.r_feedback = self.v.r_drive + self.v.pot_drive * audio(drive);
        let tone = tone.clamp(0.0, 1.0).powf(self.v.tone_taper);
        let corner = self.v.tone_low * (self.v.tone_high / self.v.tone_low).powf(tone);
        self.tone_lp.set(corner, self.sample_rate);
        self.level = self.v.level_max * level.clamp(0.0, 1.0);
    }

    /// Process one sample, in volts.
    #[inline]
    pub fn process(&mut self, vin: f64) -> f64 {
        let v = &self.v;
        // The input's DC-blocking coupling.
        let x = vin - self.input_hp.process(vin);

        // Ground leg, trapezoidal: i = (x − vc) / R, vc' = i / C.
        let k = self.t / (2.0 * v.c_ground);
        let ig = (x - self.vc - k * self.ig) / (v.r_ground + k);
        self.vc += k * (ig + self.ig);
        self.ig = ig;

        // Feedback: ig = vf / Rf + (gc vf − hf) + 2 Is sinh(vf / n Vt), solved for vf.
        let gc = 2.0 * v.c_feedback / self.t;
        let nvt = v.diode_n * VT;
        let mut vf = self.vf;
        for _ in 0..MAX_ITER {
            let e = (vf / nvt).clamp(-60.0, 60.0);
            let (sh, ch) = (e.sinh(), e.cosh());
            let f = vf / self.r_feedback + gc * vf - self.hf + 2.0 * v.diode_is * sh - ig;
            let df = 1.0 / self.r_feedback + gc + 2.0 * v.diode_is * ch / nvt;
            let step = (f / df).clamp(-0.2, 0.2);
            vf -= step;
            if step.abs() < TOL {
                break;
            }
        }
        let ic = gc * vf - self.hf;
        self.hf = gc * vf + ic;
        self.vf = vf;

        let clipped = (x + vf).clamp(-v.rail, v.rail);

        let toned = self.tone_lp.process(clipped);
        self.top_lp.process(toned) * self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 192_000.0;

    fn run(drive: f64, tone: f64, hz: f64, amp: f64) -> Vec<f64> {
        let mut od = Overdrive::new(OverdriveValues::TS808, SR);
        od.set_knobs(drive, tone, 1.0);
        let n = (SR * 0.3) as usize;
        let out: Vec<f64> = (0..n)
            .map(|i| od.process(amp * (TAU * hz * i as f64 / SR).sin()))
            .collect();
        out[n / 2..].to_vec()
    }

    fn harmonic(x: &[f64], hz: f64, h: f64) -> f64 {
        let w = TAU * hz * h / SR;
        let n = x.len() as f64;
        let (c, s) = x.iter().enumerate().fold((0.0, 0.0), |(c, s), (i, &v)| {
            let hann = 0.5 - 0.5 * (TAU * i as f64 / (n - 1.0)).cos();
            (
                c + v * hann * (w * i as f64).cos(),
                s + v * hann * (w * i as f64).sin(),
            )
        });
        4.0 * c.hypot(s) / n
    }

    #[test]
    fn quiet_input_passes_with_the_drive_gain_in_the_mids() {
        // Small signal: gain |1 + Rf / (4.7k + 56 nF)|, then the tone and top low-passes and
        // the level. About 1 in the deep bass.
        let v = OverdriveValues::TS808;
        let hz = 2_000.0;
        let mids = run(0.0, 1.0, hz, 1e-3);
        let gain = harmonic(&mids, hz, 1.0) / 1e-3 / v.level_max;
        let xc = 1.0 / (TAU * hz * v.c_ground);
        let leg = v.r_ground.hypot(xc);
        // Rf / leg carries the leg's phase: add it to 1 as a vector.
        let (re, im) = (
            1.0 + v.r_drive * v.r_ground / (leg * leg),
            v.r_drive * xc / (leg * leg),
        );
        let pole = |fc: f64| 1.0 / (1.0 + (hz / fc).powi(2)).sqrt();
        let want = re.hypot(im) * pole(v.tone_high) * pole(v.top_hz);
        assert!(
            (gain / want - 1.0).abs() < 0.15,
            "gain {gain:.2}, want {want:.2}"
        );
        let bass = run(0.0, 1.0, 60.0, 1e-3);
        let low = harmonic(&bass, 60.0, 1.0) / 1e-3 / v.level_max;
        assert!(low < 0.3 * gain, "bass gain {low:.2} vs mids {gain:.2}");
    }

    #[test]
    fn loud_input_clips_symmetrically() {
        let out = run(0.8, 1.0, 440.0, 0.3);
        let (h1, h2, h3) = (
            harmonic(&out, 440.0, 1.0),
            harmonic(&out, 440.0, 2.0),
            harmonic(&out, 440.0, 3.0),
        );
        assert!(h3 / h1 > 0.05, "third {:.3}", h3 / h1);
        assert!(h2 / h1 < 0.01, "second {:.4}", h2 / h1);
        // The diodes hold the added voltage near ±0.6 V, so the peak stays near input + 0.6.
        let peak =
            out.iter().fold(0.0f64, |m, v| m.max(v.abs())) / OverdriveValues::TS808.level_max;
        assert!(peak < 0.3 + 0.75, "peak {peak:.2} V");
    }

    #[test]
    fn tone_opens_the_highs() {
        let dark = run(0.5, 0.0, 4_000.0, 1e-3);
        let bright = run(0.5, 1.0, 4_000.0, 1e-3);
        let ratio = harmonic(&bright, 4_000.0, 1.0) / harmonic(&dark, 4_000.0, 1.0);
        // The corner moves from 850 Hz to 2.5 kHz: about 8 dB at 4 kHz.
        assert!(ratio > 2.2, "tone range at 4 kHz: {ratio:.2}");
    }

    #[test]
    fn stays_finite_on_hard_input() {
        let out = run(1.0, 0.5, 82.0, 5.0);
        assert!(
            out.iter()
                .all(|v| v.is_finite() && v.abs() <= 4.5 * OverdriveValues::TS808.level_max + 1e-9)
        );
    }
}
