//! Power amp: phase inverter, push-pull pentodes into the output transformer, negative feedback
//! and presence.
//!
//! ```text
//!  drive ─(−)─ PI ─┬─ +a ─C─┬─ grid A ─ pentodes A ─┐
//!          ▲       │        Rbias                     ├─ output transformer ─ load
//!          │       └─ −a ─C─┬─ grid B ─ pentodes B ─┘
//!          │                Rbias
//!          └──── β · presence filter ◄─────────────── output
//! ```
//!
//! - The phase inverter is a soft clipper with the gain and swing of a 12AX7 long-tailed pair.
//! - Each side's coupling capacitor charges when its power grids draw current, which shifts the
//!   bias after a loud passage (blocking) and recovers through the bias resistor.
//! - The pentodes follow Koren's model. Their plates swing against the load reflected through an
//!   ideal centre-tapped transformer, `Raa / 4` per half; when a plate falls to the knee the
//!   current stops growing and the output flattens.
//! - Fixed bias holds a set idle current; cathode bias lets the shared cathode voltage rise with
//!   the average current, so the stage compresses on long loud notes.
//! - Feedback takes the output back to the phase inverter one sample late (at 4× oversampling
//!   that is 5 µs). Presence lowers the feedback above about 2 kHz. Without feedback (British
//!   Chime), presence opens the Cut filter on the phase inverter's output instead.

use std::f64::consts::TAU;

const NEWTON_ITER: usize = 12;
const TOL: f64 = 1e-6;
/// Split between low and high band for presence and cut.
const PRESENCE_HZ: f64 = 2_000.0;
/// Grid–cathode conductance of a power tube once its grid passes the cathode.
const GRID_SIEMENS: f64 = 1.0 / 1_500.0;
const GRID_SOFTNESS: f64 = 10.0;

/// Koren's pentode model (screen current neglected).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pentode {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kp: f64,
    pub kvb: f64,
}

impl Pentode {
    pub const EL34: Pentode = Pentode {
        mu: 11.0,
        ex: 1.35,
        kg1: 650.0,
        kp: 60.0,
        kvb: 24.0,
    };
    pub const L6GC: Pentode = Pentode {
        mu: 8.7,
        ex: 1.35,
        kg1: 1460.0,
        kp: 48.0,
        kvb: 12.0,
    };
    pub const EL84: Pentode = Pentode {
        mu: 19.0,
        ex: 1.35,
        kg1: 600.0,
        kp: 200.0,
        kvb: 30.0,
    };

    /// Plate current and its derivatives with respect to Vg1k and Vpk, for screen voltage `vg2k`.
    #[inline]
    pub fn plate(&self, vgk: f64, vpk: f64, vg2k: f64) -> (f64, f64, f64) {
        let vpk = vpk.max(0.0);
        let vg2k = vg2k.max(1.0);
        let z = self.kp * (1.0 / self.mu + vgk / vg2k);
        let e1 = vg2k / self.kp * softplus(z);
        if e1 <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let knee = 2.0 * (vpk / self.kvb).atan();
        let base = e1.powf(self.ex) / self.kg1;
        let dip_dvg = self.ex * base / e1 * sigmoid(z) * knee;
        let dip_dvp = base * 2.0 / self.kvb / (1.0 + (vpk / self.kvb).powi(2));
        (base * knee, dip_dvg, dip_dvp)
    }
}

/// Smooth grid current of a power tube and its derivative.
#[inline]
fn grid_current(vgk: f64) -> (f64, f64) {
    let x = GRID_SOFTNESS * vgk;
    (
        GRID_SIEMENS * softplus(x) / GRID_SOFTNESS,
        GRID_SIEMENS * sigmoid(x),
    )
}

#[inline]
fn softplus(x: f64) -> f64 {
    if x > 30.0 { x } else { x.exp().ln_1p() }
}

#[inline]
fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bias {
    /// Negative grid supply set for this idle current per tube, in amperes.
    Fixed { idle: f64 },
    /// One resistor and bypass capacitor shared by every cathode.
    Cathode { rk: f64, ck: f64 },
}

/// What the Presence knob does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Presence {
    /// Lowers the feedback above `PRESENCE_HZ`: more treble out.
    Feedback,
    /// Opens a treble cut on the phase inverter's output (an inverted Cut control).
    Cut,
}

/// Component values of a power amp, in volts, ohms, farads and amperes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerValues {
    pub tube: Pentode,
    pub tubes_per_side: f64,
    pub b_plus: f64,
    pub screen: f64,
    /// Plate-to-plate load reflected by the output transformer.
    pub raa: f64,
    pub bias: Bias,
    /// Small-signal gain of the phase inverter to each output.
    pub pi_gain: f64,
    /// Peak swing of each phase inverter output.
    pub pi_swing: f64,
    pub coupling_c: f64,
    pub bias_r: f64,
    /// Phase inverter output impedance plus the grid stopper.
    pub source_r: f64,
    /// Global negative feedback at idle, in dB of gain reduction.
    pub feedback_db: f64,
    pub presence: Presence,
}

impl PowerValues {
    /// Reference: 1959 Super Lead. Four EL34s in fixed bias, about 8 dB of feedback.
    pub const BRITISH_CRUNCH: Self = Self {
        tube: Pentode::EL34,
        tubes_per_side: 2.0,
        b_plus: 470.0,
        screen: 460.0,
        raa: 1_700.0,
        bias: Bias::Fixed { idle: 0.035 },
        pi_gain: 27.0,
        pi_swing: 70.0,
        coupling_c: 22e-9,
        bias_r: 220e3,
        source_r: 35e3,
        feedback_db: 8.0,
        presence: Presence::Feedback,
    };

    /// Reference: Twin Reverb AB763. Four 6L6GCs in fixed bias, more feedback: lots of clean
    /// headroom.
    pub const AMERICAN_CLEAN: Self = Self {
        tube: Pentode::L6GC,
        tubes_per_side: 2.0,
        b_plus: 460.0,
        screen: 450.0,
        raa: 2_000.0,
        bias: Bias::Fixed { idle: 0.035 },
        pi_gain: 27.0,
        pi_swing: 70.0,
        coupling_c: 100e-9,
        bias_r: 220e3,
        source_r: 35e3,
        feedback_db: 12.0,
        presence: Presence::Feedback,
    };

    /// Reference: AC30. Four EL84s with a shared cathode resistor and no global feedback.
    /// The bypass capacitor is chosen for a 25 ms bias recovery, not copied.
    pub const BRITISH_CHIME: Self = Self {
        tube: Pentode::EL84,
        tubes_per_side: 2.0,
        b_plus: 330.0,
        screen: 320.0,
        raa: 4_000.0,
        bias: Bias::Cathode {
            rk: 50.0,
            ck: 500e-6,
        },
        pi_gain: 27.0,
        pi_swing: 70.0,
        coupling_c: 100e-9,
        bias_r: 220e3,
        source_r: 35e3,
        feedback_db: 0.0,
        presence: Presence::Cut,
    };

    /// Idle grid supply (fixed bias) and cathode voltage (cathode bias).
    fn idle(&self) -> (f64, f64) {
        let tubes = 2.0 * self.tubes_per_side;
        match self.bias {
            Bias::Fixed { idle } => {
                // Bisection: the plate current rises with the grid voltage.
                let f = |vg: f64| self.tube.plate(vg, self.b_plus, self.screen).0 - idle;
                (bisect(f, -200.0, 0.0), 0.0)
            }
            Bias::Cathode { rk, .. } => {
                let f = |vk: f64| {
                    let ip = self.tube.plate(-vk, self.b_plus - vk, self.screen - vk).0;
                    vk - rk * tubes * ip
                };
                (0.0, bisect(f, 0.0, 100.0))
            }
        }
    }
}

fn bisect(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let rising = f(hi) > f(lo);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if (f(mid) > 0.0) == rising {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}

/// One power amp running sample by sample. Real-time safe.
pub struct PowerAmp {
    v: PowerValues,
    dt: f64,
    grid_supply: f64,
    cathode_idle: f64,
    /// Feedback factor from the output to the phase inverter's input.
    beta: f64,
    band_coeff: f64,
    // State.
    cap: [f64; 2],
    grid: [f64; 2],
    half: f64,
    half_prev: f64,
    /// Slope of the output against the feedback loop's guess, from the last sample.
    slope: f64,
    cathode: f64,
    fb_low: f64,
    cut_low: f64,
}

impl PowerAmp {
    pub fn new(values: PowerValues, sample_rate: f64) -> Self {
        let (grid_supply, cathode_idle) = values.idle();
        let mut amp = Self {
            v: values,
            dt: 1.0 / sample_rate,
            grid_supply,
            cathode_idle,
            beta: 0.0,
            band_coeff: 0.0,
            cap: [0.0; 2],
            grid: [0.0; 2],
            half: 0.0,
            half_prev: 0.0,
            slope: -1.0,
            cathode: 0.0,
            fb_low: 0.0,
            cut_low: 0.0,
        };
        amp.set_sample_rate(sample_rate);
        amp
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.dt = 1.0 / sample_rate;
        self.band_coeff = 1.0 - (-TAU * PRESENCE_HZ / sample_rate).exp();
        self.reset();
        // β from the open-loop small-signal gain at idle (coupling capacitors as shorts).
        let g0 = (self.static_output(1e-3) - self.static_output(-1e-3)) / 2e-3;
        self.beta = if g0 > 0.0 {
            (10f64.powf(self.v.feedback_db / 20.0) - 1.0) / g0
        } else {
            0.0
        };
    }

    pub fn values(&self) -> PowerValues {
        self.v
    }

    pub fn reset(&mut self) {
        // At rest each coupling capacitor holds the grid supply: 0 V on the phase inverter's
        // side, the bias on the grid's side.
        self.cap = [-self.grid_supply; 2];
        self.grid = [self.grid_supply; 2];
        self.half = 0.0;
        self.half_prev = 0.0;
        self.slope = -1.0;
        self.cathode = self.cathode_idle;
        self.fb_low = 0.0;
        self.cut_low = 0.0;
    }

    /// Half-primary voltage for a phase inverter input held at `u`, without memory.
    fn static_output(&self, u: f64) -> f64 {
        let a = self.v.pi_swing * (self.v.pi_gain * u / self.v.pi_swing).tanh();
        let g = [self.grid_supply + a, self.grid_supply - a];
        self.solve_output(g, self.cathode_idle, 0.0)
    }

    /// Solve the half-primary voltage for grid voltages `g` and cathode `k`, from `guess`.
    #[inline]
    fn solve_output(&self, g: [f64; 2], k: f64, guess: f64) -> f64 {
        let v = &self.v;
        let rh = v.raa / 4.0 * v.tubes_per_side;
        let mut x = guess;
        for _ in 0..NEWTON_ITER {
            let (ia, _, dia) = v.tube.plate(g[0] - k, v.b_plus - x - k, v.screen - k);
            let (ib, _, dib) = v.tube.plate(g[1] - k, v.b_plus + x - k, v.screen - k);
            let f = x - rh * (ia - ib);
            let df = 1.0 + rh * (dia + dib);
            let step = (f / df).clamp(-50.0, 50.0);
            x -= step;
            if step.abs() < TOL {
                break;
            }
        }
        x
    }

    /// Phase inverter (and the Cut filter) for input `u`: its output and the Cut filter's next
    /// state. Pure.
    #[inline]
    fn phase_inverter(&self, u: f64, presence: f64) -> (f64, f64) {
        let v = &self.v;
        let a = v.pi_swing * (v.pi_gain * u / v.pi_swing).tanh();
        match v.presence {
            Presence::Cut => {
                let low = self.cut_low + self.band_coeff * (a - self.cut_low);
                (low + (0.25 + 0.75 * presence) * (a - low), low)
            }
            Presence::Feedback => (a, self.cut_low),
        }
    }

    /// Grids, coupling capacitors and output for a phase inverter output `a`, from the current
    /// state. Pure: returns (grids, capacitor voltages, half-primary voltage).
    #[inline]
    fn forward(&self, a: f64) -> ([f64; 2], [f64; 2], f64) {
        let v = &self.v;
        let r = v.source_r + self.dt / v.coupling_c;
        let k = self.cathode;
        let supply = self.grid_supply;
        let mut grid = self.grid;
        let mut cap = self.cap;
        for (side, drive) in [a, -a].into_iter().enumerate() {
            // Unknown: the grid voltage. The capacitor integrates the current it passes. Well
            // below the cathode no grid current flows and the circuit is linear: solve it
            // directly and skip Newton.
            let linear = (drive - self.cap[side] + r * supply / v.bias_r) / (1.0 + r / v.bias_r);
            let no_grid_current = linear - k < -1.0;
            let (mut g, iterations) = if no_grid_current {
                (linear, 0)
            } else {
                (grid[side], NEWTON_ITER)
            };
            for _ in 0..iterations {
                let (ig, dig) = grid_current(g - k);
                let ic = (g - supply) / v.bias_r + ig;
                let f = g - drive + self.cap[side] + r * ic;
                let df = 1.0 + r * (1.0 / v.bias_r + dig);
                let step = (f / df).clamp(-50.0, 50.0);
                g -= step;
                if step.abs() < TOL {
                    break;
                }
            }
            let ic = (g - supply) / v.bias_r + grid_current(g - k).0;
            cap[side] = self.cap[side] + self.dt * ic / v.coupling_c;
            grid[side] = g;
        }
        let half = self.solve_output(grid, k, self.half);
        (grid, cap, half)
    }

    /// One sample. `drive` is the preamp's output after the Master pot, in volts; `presence` is
    /// the knob in `0..=1`. Returns the half-primary voltage (the output transformer's swing).
    #[inline]
    pub fn process(&mut self, drive: f64, presence: f64) -> f64 {
        // The feedback signal is linear in this sample's output h: fb = alpha·h + gamma (the
        // presence band split is a one-pole filter).
        let c = self.band_coeff;
        let w = match self.v.presence {
            Presence::Feedback => 1.0 - 0.9 * presence,
            Presence::Cut => 1.0,
        };
        let alpha = c + w * (1.0 - c);
        let gamma = self.fb_low * (1.0 - c) * (1.0 - w);
        let input = |h: f64| drive - self.beta * (alpha * h + gamma);

        // Solve h = H(input(h)) with the secant method: no delay in the feedback loop.
        let eval = |h: f64| {
            let (a, cut_low) = self.phase_inverter(input(h), presence);
            (self.forward(a), cut_low)
        };
        // Start from the output extrapolated from the last two samples, and take the first step
        // with the loop's slope from the last sample: two evaluations usually settle it.
        let guess = 2.0 * self.half - self.half_prev;
        let mut best = eval(guess);
        if self.beta != 0.0 {
            let (mut h0, mut r0) = (guess, best.0.2 - guess);
            let mut slope = self.slope;
            let mut h1 = h0 - r0 / (slope - 1.0);
            for _ in 0..6 {
                if r0.abs() < 1e-3 {
                    break;
                }
                best = eval(h1);
                let r1 = best.0.2 - h1;
                if r1 != r0 && h1 != h0 {
                    // dH/dh, kept negative: the loop is negative feedback.
                    slope = (1.0 + (r1 - r0) / (h1 - h0)).min(-1e-3);
                }
                if r1.abs() < 1e-3 || r1 == r0 {
                    break;
                }
                let h2 = h1 - r1 * (h1 - h0) / (r1 - r0);
                (h0, r0, h1) = (h1, r1, h2);
            }
            self.slope = slope;
        }
        let ((grid, cap, half), cut_low) = best;
        self.half_prev = self.half;
        self.grid = grid;
        self.cap = cap;
        self.half = half;
        self.cut_low = cut_low;

        let v = self.v;
        if let Bias::Cathode { rk, ck } = v.bias {
            let k = self.cathode;
            let ia = v
                .tube
                .plate(grid[0] - k, v.b_plus - half - k, v.screen - k)
                .0;
            let ib = v
                .tube
                .plate(grid[1] - k, v.b_plus + half - k, v.screen - k)
                .0;
            let current = v.tubes_per_side * (ia + ib);
            self.cathode += self.dt * (current - self.cathode / rk) / ck;
        }
        self.fb_low += c * (half - self.fb_low);
        half
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 192_000.0;

    fn sine(amp: &mut PowerAmp, level: f64, hz: f64, secs: f64, presence: f64) -> Vec<f64> {
        let w = TAU * hz / SR;
        (0..(secs * SR) as usize)
            .map(|i| amp.process(level * (w * i as f64).sin(), presence))
            .collect()
    }

    fn peak(x: &[f64]) -> f64 {
        x.iter().fold(0.0f64, |m, v| m.max(v.abs()))
    }

    #[test]
    fn idle_points() {
        for (values, lo, hi) in [
            (PowerValues::BRITISH_CRUNCH, -60.0, -20.0),
            (PowerValues::AMERICAN_CLEAN, -70.0, -25.0),
        ] {
            let (vg, _) = values.idle();
            assert!((lo..hi).contains(&vg), "{vg} V");
            let ip = values.tube.plate(vg, values.b_plus, values.screen).0;
            assert!((ip - 0.035).abs() < 1e-6, "{ip} A");
        }
        // AC30-style cathode bias: around 10 V on the cathode, a hot idle current.
        let values = PowerValues::BRITISH_CHIME;
        let (_, vk) = values.idle();
        assert!((5.0..15.0).contains(&vk), "{vk} V");
        let per_tube = vk / 50.0 / 4.0;
        assert!((0.03..0.06).contains(&per_tube), "{per_tube} A");
    }

    #[test]
    fn matches_ngspice_static_transfer() {
        // `ngspice -b spice/push_pull.cir`: two EL34s per side, grids at the idle bias ± a.
        assert!((PowerValues::BRITISH_CRUNCH.idle().0 + 43.67556074793487).abs() < 1e-6);
        let values = PowerValues::BRITISH_CRUNCH;
        let amp = PowerAmp::new(values, SR);
        let (vg, _) = values.idle();
        for (a, want) in [
            (1.0, 7.927104),
            (10.0, 86.56127),
            (30.0, 333.4437),
            (60.0, 449.2617),
        ] {
            let got = amp.solve_output([vg + a, vg - a], 0.0, 0.0);
            assert!(
                (got - want).abs() < 0.01,
                "a = {a}: {got} vs {want} (grid {vg})"
            );
        }
    }

    #[test]
    fn feedback_lowers_the_gain_by_its_design_value() {
        for values in [PowerValues::BRITISH_CRUNCH, PowerValues::AMERICAN_CLEAN] {
            let mut with = PowerAmp::new(values, SR);
            let open = PowerValues {
                feedback_db: 0.0,
                ..values
            };
            let mut without = PowerAmp::new(open, SR);
            let g_with = peak(&sine(&mut with, 0.01, 500.0, 0.2, 0.0)[19_200..]);
            let g_without = peak(&sine(&mut without, 0.01, 500.0, 0.2, 0.0)[19_200..]);
            let db = 20.0 * (g_without / g_with).log10();
            assert!((db - values.feedback_db).abs() < 1.0, "{db} dB");
        }
    }

    #[test]
    fn hard_drive_saturates_within_the_supply() {
        for values in [
            PowerValues::BRITISH_CRUNCH,
            PowerValues::AMERICAN_CLEAN,
            PowerValues::BRITISH_CHIME,
        ] {
            let mut amp = PowerAmp::new(values, SR);
            let soft = peak(&sine(&mut amp, 0.05, 200.0, 0.2, 0.5)[19_200..]);
            amp.reset();
            let hard = peak(&sine(&mut amp, 50.0, 200.0, 0.2, 0.5)[19_200..]);
            assert!(hard < values.b_plus, "{values:?}: {hard}");
            // A thousand times the drive gives far less than a thousand times the swing.
            assert!(hard < 200.0 * soft, "{values:?}: soft {soft}, hard {hard}");
        }
    }

    #[test]
    fn grid_current_shifts_the_bias_then_recovers() {
        let mut amp = PowerAmp::new(PowerValues::AMERICAN_CLEAN, SR);
        let rest = amp.cap[0];
        let shift = |amp: &PowerAmp| (amp.cap[0] - rest).abs().max((amp.cap[1] - rest).abs());
        // Hard enough to drive the grids past the cathode despite 12 dB of feedback.
        sine(&mut amp, 20.0, 200.0, 0.1, 0.5);
        let charged = shift(&amp);
        assert!(charged > 1.0, "{charged} V");
        sine(&mut amp, 0.0, 200.0, 0.3, 0.5);
        let left = shift(&amp);
        assert!(left < 0.01 * charged, "{left} V");
    }

    #[test]
    fn cathode_bias_compresses_long_loud_notes() {
        let mut amp = PowerAmp::new(PowerValues::BRITISH_CHIME, SR);
        let idle = amp.cathode;
        // Driven into class AB but short of grid current: the average current rises.
        let out = sine(&mut amp, 0.5, 200.0, 0.3, 0.5);
        assert!(amp.cathode > idle + 0.5, "{idle} → {}", amp.cathode);
        // The first cycles come out louder than the last.
        let first = peak(&out[..1_920]);
        let last = peak(&out[out.len() - 1_920..]);
        assert!(last < first, "first {first}, last {last}");
    }

    #[test]
    fn presence_brings_out_the_treble() {
        for values in [
            PowerValues::BRITISH_CRUNCH,
            PowerValues::AMERICAN_CLEAN,
            PowerValues::BRITISH_CHIME,
        ] {
            let level = |presence: f64| {
                let mut amp = PowerAmp::new(values, SR);
                peak(&sine(&mut amp, 0.01, 6_000.0, 0.1, presence)[9_600..])
            };
            let db = 20.0 * (level(1.0) / level(0.0)).log10();
            assert!(db > 3.0, "{values:?}: {db} dB");
        }
    }
}
