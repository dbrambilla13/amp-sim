//! Offline cabinet IR convolution for rendered files: one FFT over the whole signal, keeping
//! the cabinet's tail. The plugin uses `amp_core::Cabinet`, which matches it sample for sample
//! up to that tail. IRs are prepared by `amp_core::prepare_ir` in both.

use realfft::RealFftPlanner;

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
}
