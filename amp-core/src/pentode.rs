//! Power pentodes: plate and screen currents for given grid, plate and screen voltages.
//!
//! Two models. Koren's is smooth everywhere and fitted to a few datasheet points; its knee (the
//! plate current falling as the plate nears the cathode) is an arctangent, gentler than real
//! tubes. Ayumi Nakabayashi's generic pentode model (v3.10, 2008) is fitted to whole plate
//! curves: the plate current stops at a space-charge limit that grows as Va^1.5, so the knee is
//! sharp, and the screen takes the cathode current the plate cannot. Its EL34 shows the tube
//! bottoming out at a few tens of volts, as the datasheet curves do.

/// A power pentode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pentode {
    Koren(Koren),
    Ayumi(Ayumi),
}

/// Koren's pentode model. The screen takes the part of the cathode current that Koren's knee
/// term keeps from the plate: a little at idle, as much as the plate near the knee.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Koren {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kp: f64,
    pub kvb: f64,
}

/// The fitted constants of Ayumi's generic pentode model, named after the terms they enter. The
/// shape constants common to every tube (the knee's 15, 10 and 1250 V) are in [`Ayumi::plate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ayumi {
    /// Contact potential added to the grid voltage.
    pub grid_offset: f64,
    /// Cathode current above the grid's zero: `k · (Vg + Vg2/mu)^1.5`.
    pub k: f64,
    pub mu: f64,
    /// Below zero grid the current falls as `ik · (m1 · Vg2)^m1_ex · (m2 · (Vg + Vg2/mu2))^m2_ex`.
    pub ik: f64,
    pub m1: f64,
    pub m1_ex: f64,
    pub m2: f64,
    pub mu2: f64,
    pub m2_ex: f64,
    /// Space-charge limit of the plate current: `child · Va^1.5`.
    pub child: f64,
    /// Share of the cathode current that the screen takes with the plate high.
    pub screen_share: f64,
}

impl Pentode {
    /// Ayumi's EL34 (v3.10).
    pub const EL34: Pentode = Pentode::Ayumi(Ayumi {
        grid_offset: 0.29360503,
        k: 0.0033402929,
        mu: 12.216969,
        ik: 0.0019762451,
        m1: 0.040003405,
        m1_ex: -0.73308055,
        m2: 0.67171782,
        mu2: 8.2063559,
        m2_ex: 2.2330806,
        child: 0.0020885491,
        screen_share: 0.12382586,
    });
    pub const L6GC: Pentode = Pentode::Koren(Koren {
        mu: 8.7,
        ex: 1.35,
        kg1: 1460.0,
        kp: 48.0,
        kvb: 12.0,
    });
    pub const EL84: Pentode = Pentode::Koren(Koren {
        mu: 19.0,
        ex: 1.35,
        kg1: 600.0,
        kp: 200.0,
        kvb: 30.0,
    });

    /// Plate current and its derivatives with respect to Vg1k and Vpk, for screen voltage `vg2k`.
    #[inline]
    pub fn plate(&self, vgk: f64, vpk: f64, vg2k: f64) -> (f64, f64, f64) {
        match self {
            Pentode::Koren(t) => t.plate(vgk, vpk, vg2k),
            Pentode::Ayumi(t) => {
                let ip = t.currents(D::grid(vgk), D::plate(vpk), vg2k).0;
                (ip.v, ip.g, ip.p)
            }
        }
    }

    /// Screen current, for the same voltages as [`Pentode::plate`].
    #[inline]
    pub fn screen(&self, vgk: f64, vpk: f64, vg2k: f64) -> f64 {
        match self {
            Pentode::Koren(t) => t.screen(vgk, vpk, vg2k),
            Pentode::Ayumi(t) => t.currents(D::grid(vgk), D::plate(vpk), vg2k).1.v,
        }
    }
}

impl Koren {
    #[inline]
    fn plate(&self, vgk: f64, vpk: f64, vg2k: f64) -> (f64, f64, f64) {
        // Below 0 V the plate draws nothing and the current is flat in Vpk.
        let flat = vpk <= 0.0;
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
        let dip_dvp = if flat {
            0.0
        } else {
            base * 2.0 / self.kvb / (1.0 + (vpk / self.kvb).powi(2))
        };
        (base * knee, dip_dvg, dip_dvp)
    }

    #[inline]
    fn screen(&self, vgk: f64, vpk: f64, vg2k: f64) -> f64 {
        let vpk = vpk.max(0.0);
        let vg2k = vg2k.max(1.0);
        let e1 = vg2k / self.kp * softplus(self.kp * (1.0 / self.mu + vgk / vg2k));
        if e1 <= 0.0 {
            return 0.0;
        }
        e1.powf(self.ex) / self.kg1 * (std::f64::consts::PI - 2.0 * (vpk / self.kvb).atan())
    }
}

/// Width of the smooth minimum that replaces the model's hard limits, in amperes: the knee
/// rounds over about a milliampere, so Newton's method sees a continuous slope.
const SMOOTH_A: f64 = 1e-3;

impl Ayumi {
    /// Plate and screen currents. The model's grid current is left out: the power amp has its
    /// own (`grid_current` in `power.rs`), and the cathode current it takes is small.
    #[inline]
    fn currents(&self, vgk: D, vpk: D, vg2k: f64) -> (D, D) {
        let vs = vg2k.max(1.0);
        let va = vpk.max0();
        let gg = vgk + self.grid_offset;
        // Cathode current: a 3/2 power law above zero grid, a steeper fit below it that meets
        // it at zero. Both vanish at cutoff, where `gg + vs/mu` reaches zero.
        let ik = if gg.v > 0.0 {
            (gg + vs / self.mu).max0().powf(1.5) * self.k
        } else {
            (gg + vs / self.mu2).max0().scale(self.m2).powf(self.m2_ex)
                * (self.ik * (self.m1 * vs).powf(self.m1_ex))
        };
        // Low plates send some of it back to the cathode.
        let ik2 = ik
            * (va / vs * -15.0)
                .exp()
                .add(-(-15f64).exp())
                .scale(-0.4)
                .add(1.0);
        // The screen's share grows as the plate falls below about 10 V.
        let share = va.recip_plus(10.0).scale(10.0).powf(1.5);
        let ig2t = ik2 * share.scale(1.0 - self.screen_share).add(self.screen_share);
        // The plate's pull on the space charge, then the space-charge limits.
        let ik3 = ik2 * va.add(1250.0).scale(1.0 / (vs + 1250.0));
        let reach = if va.v < vs { D::constant(vs) } else { va };
        let ik4 = smooth_min(ik3, reach.powf(1.5).scale(self.child));
        let ip = smooth_min(ik4 - ig2t, va.powf(1.5).scale(self.child)).max0();
        (ip, (ik4 - ip).max0())
    }
}

/// `a` and `b`'s minimum, rounded over [`SMOOTH_A`].
#[inline]
fn smooth_min(a: D, b: D) -> D {
    let d = a - b;
    let r = (d * d).add(SMOOTH_A * SMOOTH_A).sqrt();
    (a + b - r).scale(0.5)
}

/// A value with its derivatives with respect to the grid voltage (`g`) and the plate voltage
/// (`p`): forward-mode differentiation, so the model's slopes are exact.
#[derive(Debug, Clone, Copy)]
struct D {
    v: f64,
    g: f64,
    p: f64,
}

impl D {
    fn constant(v: f64) -> D {
        D { v, g: 0.0, p: 0.0 }
    }
    fn grid(v: f64) -> D {
        D { v, g: 1.0, p: 0.0 }
    }
    fn plate(v: f64) -> D {
        D { v, g: 0.0, p: 1.0 }
    }
    fn chain(self, v: f64, dv: f64) -> D {
        D {
            v,
            g: dv * self.g,
            p: dv * self.p,
        }
    }
    fn scale(self, k: f64) -> D {
        D {
            v: self.v * k,
            g: self.g * k,
            p: self.p * k,
        }
    }
    fn add(self, k: f64) -> D {
        D {
            v: self.v + k,
            ..self
        }
    }
    fn max0(self) -> D {
        if self.v > 0.0 { self } else { D::constant(0.0) }
    }
    /// `self^e` for `self ≥ 0`.
    fn powf(self, e: f64) -> D {
        if self.v <= 0.0 {
            return D::constant(0.0);
        }
        let y = self.v.powf(e);
        self.chain(y, e * y / self.v)
    }
    fn exp(self) -> D {
        let y = self.v.exp();
        self.chain(y, y)
    }
    fn sqrt(self) -> D {
        let y = self.v.sqrt();
        self.chain(y, 0.5 / y)
    }
    /// `1 / (self + c)`.
    fn recip_plus(self, c: f64) -> D {
        let y = 1.0 / (self.v + c);
        self.chain(y, -y * y)
    }
}

impl std::ops::Add for D {
    type Output = D;
    fn add(self, o: D) -> D {
        D {
            v: self.v + o.v,
            g: self.g + o.g,
            p: self.p + o.p,
        }
    }
}

impl std::ops::Add<f64> for D {
    type Output = D;
    fn add(self, k: f64) -> D {
        D::add(self, k)
    }
}

impl std::ops::Sub for D {
    type Output = D;
    fn sub(self, o: D) -> D {
        D {
            v: self.v - o.v,
            g: self.g - o.g,
            p: self.p - o.p,
        }
    }
}

impl std::ops::Mul for D {
    type Output = D;
    fn mul(self, o: D) -> D {
        D {
            v: self.v * o.v,
            g: self.g * o.v + self.v * o.g,
            p: self.p * o.v + self.v * o.p,
        }
    }
}

impl std::ops::Mul<f64> for D {
    type Output = D;
    fn mul(self, k: f64) -> D {
        self.scale(k)
    }
}

impl std::ops::Div<f64> for D {
    type Output = D;
    fn div(self, k: f64) -> D {
        self.scale(1.0 / k)
    }
}

#[inline]
pub(crate) fn softplus(x: f64) -> f64 {
    if x > 30.0 { x } else { x.exp().ln_1p() }
}

#[inline]
pub(crate) fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plate and screen currents of Ayumi's EL34 from ngspice (the published subcircuit, v3.10),
    /// screen at 460 V: (Vg1, Va, Ia, Ig2) in volts and amperes.
    const NGSPICE_EL34: [(f64, f64, f64, f64); 36] = [
        (0.0, 10.0, 6.604572e-02, 3.431823e-01),
        (0.0, 25.0, 2.610686e-01, 2.180478e-01),
        (0.0, 50.0, 4.150756e-01, 1.320100e-01),
        (0.0, 100.0, 4.934797e-01, 1.136134e-01),
        (0.0, 200.0, 5.579692e-01, 1.037231e-01),
        (0.0, 400.0, 6.541092e-01, 9.928746e-02),
        (-10.0, 10.0, 6.604572e-02, 1.984992e-01),
        (-10.0, 25.0, 2.027037e-01, 1.070206e-01),
        (-10.0, 50.0, 2.683251e-01, 8.533768e-02),
        (-10.0, 100.0, 3.190094e-01, 7.344522e-02),
        (-10.0, 200.0, 3.606986e-01, 6.705169e-02),
        (-10.0, 400.0, 4.228481e-01, 6.418426e-02),
        (-20.0, 10.0, 6.327176e-02, 9.047116e-02),
        (-20.0, 25.0, 1.178032e-01, 6.219607e-02),
        (-20.0, 50.0, 1.559398e-01, 4.959484e-02),
        (-20.0, 100.0, 1.853955e-01, 4.268342e-02),
        (-20.0, 200.0, 2.096236e-01, 3.896776e-02),
        (-20.0, 400.0, 2.457424e-01, 3.730132e-02),
        (-30.0, 10.0, 3.084412e-02, 4.410345e-02),
        (-30.0, 25.0, 5.742746e-02, 3.031973e-02),
        (-30.0, 50.0, 7.601852e-02, 2.417680e-02),
        (-30.0, 100.0, 9.037774e-02, 2.080758e-02),
        (-30.0, 200.0, 1.021886e-01, 1.899625e-02),
        (-30.0, 400.0, 1.197961e-01, 1.818388e-02),
        (-40.0, 10.0, 1.062396e-02, 1.519100e-02),
        (-40.0, 25.0, 1.978033e-02, 1.044334e-02),
        (-40.0, 50.0, 2.618385e-02, 8.327465e-03),
        (-40.0, 100.0, 3.112974e-02, 7.166969e-03),
        (-40.0, 200.0, 3.519789e-02, 6.543072e-03),
        (-40.0, 400.0, 4.126262e-02, 6.263261e-03),
        (-50.0, 10.0, 1.284839e-03, 1.837167e-03),
        (-50.0, 25.0, 2.392193e-03, 1.262995e-03),
        (-50.0, 50.0, 3.166622e-03, 1.007106e-03),
        (-50.0, 100.0, 3.764773e-03, 8.667579e-04),
        (-50.0, 200.0, 4.256775e-03, 7.913051e-04),
        (-50.0, 400.0, 4.990248e-03, 7.574654e-04),
    ];

    #[test]
    fn el34_matches_ngspice() {
        for (vg, va, ia, ig2) in NGSPICE_EL34 {
            let t = Pentode::EL34;
            let (ip, _, _) = t.plate(vg, va, 460.0);
            let is = t.screen(vg, va, 460.0);
            assert!(
                (ip - ia).abs() < 0.01 * ia + 2e-3,
                "Ia at {vg}, {va}: {ip} vs {ia}"
            );
            assert!(
                (is - ig2).abs() < 0.02 * ig2 + 2e-3,
                "Ig2 at {vg}, {va}: {is} vs {ig2}"
            );
        }
    }

    #[test]
    fn derivatives_match_finite_differences() {
        let t = Pentode::EL34;
        let h = 1e-4;
        for vg in [-50.0, -40.0, -25.0, -10.0, 0.0, 5.0] {
            for va in [5.0, 20.0, 60.0, 150.0, 400.0, 700.0] {
                let (_, dg, dp) = t.plate(vg, va, 460.0);
                let ng = (t.plate(vg + h, va, 460.0).0 - t.plate(vg - h, va, 460.0).0) / (2.0 * h);
                let np = (t.plate(vg, va + h, 460.0).0 - t.plate(vg, va - h, 460.0).0) / (2.0 * h);
                assert!(
                    (dg - ng).abs() < 1e-6 + 1e-3 * ng.abs(),
                    "dIa/dVg at {vg}, {va}"
                );
                assert!(
                    (dp - np).abs() < 1e-6 + 1e-3 * np.abs(),
                    "dIa/dVa at {vg}, {va}"
                );
            }
        }
    }

    #[test]
    fn plate_current_rises_with_plate_and_grid() {
        // The power amp's output solve needs it: one root, found by Newton with bisection.
        let t = Pentode::EL34;
        for vg in [-60.0, -40.0, -20.0, 0.0, 10.0] {
            for va in [0.5, 3.0, 10.0, 30.0, 100.0, 300.0, 900.0] {
                let (_, dg, dp) = t.plate(vg, va, 460.0);
                assert!(dg >= 0.0 && dp >= 0.0, "slopes at {vg}, {va}: {dg}, {dp}");
            }
        }
    }
}
