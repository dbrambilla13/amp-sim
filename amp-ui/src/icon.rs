//! The app's icon, drawn in code in the rack's look: an amp head in white lines on black, with
//! its knobs and the amber light. [`rgba`] rasterises it at any size, so the window, the Mac
//! bundle (`cargo xtask icon`) and any later target take it from one place, with no image files
//! in git.

use crate::theme::{ACCENT, BLACK, DIM, GREY, Rgb, WHITE};

/// The icon as RGBA bytes, `size` × `size`, rows from the top.
pub fn rgba(size: u32) -> Vec<u8> {
    let n = size as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Centre of the pixel, in units of the icon (0..1).
            let p = ((x as f32 + 0.5) / n, (y as f32 + 0.5) / n);
            let (rgb, alpha) = pixel(p, 1.0 / n);
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (alpha * 255.0).round() as u8]);
        }
    }
    out
}

/// Colour (straight, not premultiplied) and coverage at `p`; `px` is one pixel in icon units.
fn pixel(p: (f32, f32), px: f32) -> ([u8; 3], f32) {
    // Tile: a rounded square with a margin, as both macOS and Windows expect.
    let tile = rounded_box(p, (0.5, 0.5), (0.41, 0.41), 0.09);
    let alpha = coverage(tile, px);
    if alpha <= 0.0 {
        return ([0, 0, 0], 0.0);
    }
    let mut c = to_f(BLACK);
    let line = 0.018_f32.max(px);
    let fine = 0.011_f32.max(px * 0.8);

    // The tile's edge.
    paint(&mut c, DIM, coverage(tile.abs() - fine * 0.5, px));

    // The head: cabinet, handle, grille cloth over a control panel.
    let head = rounded_box(p, (0.5, 0.53), (0.31, 0.19), 0.025);
    paint(&mut c, WHITE, coverage(head.abs() - line * 0.5, px));
    let handle = rounded_box(p, (0.5, 0.315), (0.09, 0.025), 0.02);
    paint(&mut c, WHITE, coverage(handle.abs() - line * 0.5, px));

    // Grille: diagonal weave inside its frame, then the frame.
    let grille = rounded_box(p, (0.5, 0.47), (0.27, 0.095), 0.012);
    if grille < 0.0 {
        let period = 0.045;
        let d = ((p.0 + p.1) / period).fract() - 0.5;
        paint(&mut c, DIM, coverage(d.abs() * period - fine * 0.5, px));
    }
    paint(&mut c, GREY, coverage(grille.abs() - fine * 0.5, px));

    // Panel: four knobs and the light.
    for i in 0..4 {
        let cx = 0.29 + i as f32 * 0.105;
        let knob = dist(p, (cx, 0.645)) - 0.03;
        paint(&mut c, WHITE, coverage(knob.abs() - fine * 0.6, px));
    }
    let light = dist(p, (0.71, 0.645)) - 0.026;
    paint(&mut c, ACCENT, coverage(light, px));

    (to_u8(c), alpha)
}

/// Signed distance to a box centred on `c` with half sizes `h` and corner radius `r`.
fn rounded_box(p: (f32, f32), c: (f32, f32), h: (f32, f32), r: f32) -> f32 {
    let q = ((p.0 - c.0).abs() - h.0 + r, (p.1 - c.1).abs() - h.1 + r);
    let outside = (q.0.max(0.0).powi(2) + q.1.max(0.0).powi(2)).sqrt();
    outside + q.0.max(q.1).min(0.0) - r
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// How much of a pixel a shape with signed distance `d` covers.
fn coverage(d: f32, px: f32) -> f32 {
    (0.5 - d / px).clamp(0.0, 1.0)
}

fn paint(c: &mut [f32; 3], ink: Rgb, a: f32) {
    let ink = to_f(ink);
    for i in 0..3 {
        c[i] += (ink[i] - c[i]) * a;
    }
}

fn to_f(c: Rgb) -> [f32; 3] {
    [c.0 as f32, c.1 as f32, c.2 as f32]
}

fn to_u8(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_are_clear_and_the_light_is_amber() {
        let size = 256;
        let img = rgba(size);
        assert_eq!(img.len(), (size * size * 4) as usize);
        let at = |x: u32, y: u32| {
            let i = ((y * size + x) * 4) as usize;
            [img[i], img[i + 1], img[i + 2], img[i + 3]]
        };
        assert_eq!(at(0, 0)[3], 0);
        assert_eq!(at(size - 1, size - 1)[3], 0);
        // Inside the tile, away from every line: opaque black.
        assert_eq!(at(size / 2, (0.78 * size as f32) as u32), [0, 0, 0, 255]);
        let light = at((0.71 * size as f32) as u32, (0.645 * size as f32) as u32);
        assert_eq!(light, [ACCENT.0, ACCENT.1, ACCENT.2, 255]);
    }
}
