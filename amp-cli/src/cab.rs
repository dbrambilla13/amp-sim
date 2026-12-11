//! Offline cabinet IR convolution, for listening tests only: the plugin never simulates the cabinet.

use anyhow::{Result, bail};
use realfft::RealFftPlanner;

/// Prepare an IR for a signal at `sample_rate`: resample it if needed and scale it to unit
/// energy, so that the cabinet does not change the loudness of a broadband signal and the three
/// archetypes compare at similar levels.
pub fn prepare_ir(ir: Vec<f32>, ir_rate: u32, sample_rate: u32) -> Result<Vec<f32>> {
    if ir.is_empty() {
        bail!("the IR is empty");
    }
    let mut ir = if ir_rate == sample_rate {
        ir
    } else {
        resample(&ir, ir_rate, sample_rate)
    };
    let energy: f64 = ir.iter().map(|&v| (v as f64) * (v as f64)).sum();
    if energy <= 0.0 {
        bail!("the IR is silent");
    }
    let scale = (1.0 / energy.sqrt()) as f32;
    ir.iter_mut().for_each(|v| *v *= scale);
    Ok(ir)
}

/// Full linear convolution through one large FFT. The output is `signal.len() + ir.len() - 1`
/// long, so the cabinet's tail is kept.
pub fn convolve(signal: &[f32], ir: &[f32]) -> Vec<f32> {
    if signal.is_empty() || ir.is_empty() {
        return Vec::new();
    }
    let out_len = signal.len() + ir.len() - 1;
    let n = out_len.next_power_of_two();
    let mut planner = RealFftPlanner::<f64>::new();
    let fwd = planner.plan_fft_forward(n);
    let inv = planner.plan_fft_inverse(n);

    let spectrum = |x: &[f32]| {
        let mut buf = fwd.make_input_vec();
        for (b, &v) in buf.iter_mut().zip(x) {
            *b = v as f64;
        }
        let mut spec = fwd.make_output_vec();
        fwd.process(&mut buf, &mut spec).expect("FFT sizes match");
        spec
    };
    let mut a = spectrum(signal);
    let b = spectrum(ir);
    for (x, y) in a.iter_mut().zip(&b) {
        *x *= y;
    }
    let mut out = inv.make_output_vec();
    inv.process(&mut a, &mut out).expect("FFT sizes match");
    let norm = 1.0 / n as f64;
    out.truncate(out_len);
    out.into_iter().map(|v| (v * norm) as f32).collect()
}

/// Windowed-sinc resampling (Blackman, 64 zero crossings each side). Offline and slow, but
/// IRs are short.
fn resample(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    use std::f64::consts::PI;
    const HALF: f64 = 64.0;
    let ratio = to as f64 / from as f64;
    let cutoff = ratio.min(1.0); // lowpass at the lower Nyquist
    let out_len = ((x.len() as f64) * ratio).ceil() as usize;
    let half_width = HALF / cutoff;
    (0..out_len)
        .map(|j| {
            let t = j as f64 / ratio;
            let lo = (t - half_width).ceil().max(0.0) as usize;
            let hi = ((t + half_width).floor() as usize).min(x.len() - 1);
            let mut acc = 0.0;
            for (i, &v) in x.iter().enumerate().take(hi + 1).skip(lo) {
                let d = i as f64 - t;
                let arg = d * cutoff;
                let sinc = if arg.abs() < 1e-12 {
                    1.0
                } else {
                    (PI * arg).sin() / (PI * arg)
                };
                let w = 0.42
                    + 0.5 * (PI * d / half_width).cos()
                    + 0.08 * (2.0 * PI * d / half_width).cos();
                acc += v as f64 * sinc * cutoff * w;
            }
            acc as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn direct(x: &[f32], h: &[f32]) -> Vec<f32> {
        let mut y = vec![0.0; x.len() + h.len() - 1];
        for (i, &a) in x.iter().enumerate() {
            for (j, &b) in h.iter().enumerate() {
                y[i + j] += a * b;
            }
        }
        y
    }

    #[test]
    fn matches_direct_convolution() {
        let x: Vec<f32> = (0..1000)
            .map(|i| ((i * 7919) % 101) as f32 / 50.0 - 1.0)
            .collect();
        let h: Vec<f32> = (0..77)
            .map(|i| (-(i as f32) / 20.0).exp() * if i % 2 == 0 { 1.0 } else { -0.5 })
            .collect();
        let fast = convolve(&x, &h);
        let slow = direct(&x, &h);
        assert_eq!(fast.len(), slow.len());
        for (a, b) in fast.iter().zip(&slow) {
            assert!((a - b).abs() < 1e-4, "{a} vs {b}");
        }
    }

    #[test]
    fn unit_impulse_is_identity() {
        let x = vec![0.1, -0.4, 0.9, 0.0, 0.3];
        let y = convolve(&x, &[1.0]);
        for (a, b) in x.iter().zip(&y) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    #[test]
    fn ir_gets_unit_energy() {
        let ir = prepare_ir(vec![0.5, 0.5, 0.5, 0.5], 48_000, 48_000).unwrap();
        let e: f32 = ir.iter().map(|v| v * v).sum();
        assert!((e - 1.0).abs() < 1e-6);
    }

    #[test]
    fn resampling_keeps_length_ratio_and_tone() {
        // A 1 kHz tone at 44.1 kHz resampled to 48 kHz still completes a cycle every 48 samples.
        let x: Vec<f32> = (0..4410)
            .map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / 44_100.0).sin())
            .collect();
        let y = resample(&x, 44_100, 48_000);
        assert_eq!(y.len(), 4800);
        for (i, &v) in y.iter().enumerate().take(3000).skip(1000) {
            let expect = (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin();
            assert!((v - expect).abs() < 1e-2, "{i}: {v} vs {expect}");
        }
    }

    #[test]
    fn rejects_silent_ir() {
        assert!(prepare_ir(vec![0.0; 10], 48_000, 48_000).is_err());
        assert!(prepare_ir(vec![], 48_000, 48_000).is_err());
    }
}
