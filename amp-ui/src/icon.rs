//! The app's icon, drawn in code in the rack's look: an amp head in white lines on black, with
//! its knobs and the amber light. [`rgba`] rasterises it at any size, so the window, the Mac
//! bundle, the Windows `.exe` ([`ico`]) and any later target take it from one place, with no image files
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

/// The icon as a PNG file, `size` × `size`.
pub fn png(size: u32) -> Vec<u8> {
    encode_png(size, &rgba(size))
}

/// The icon as a Windows `.ico` file holding a PNG for each of `sizes` (at most 256), the
/// form Windows Vista and later read.
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| (s.min(256), png(s.min(256))))
        .collect();
    let mut out = Vec::new();
    // Header: reserved, type 1 (icon), count.
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, data) in &images {
        // 256 is written as 0.
        let side = (*size % 256) as u8;
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // colour planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &images {
        out.extend_from_slice(data);
    }
    out
}

/// An RGBA image as a PNG, with the image data in uncompressed deflate blocks: no dependency;
/// `iconutil` compresses its own output, and an `.ico` of a few sizes stays small enough.
fn encode_png(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(rgba.len() + size as usize);
    for row in rgba.chunks(size as usize * 4) {
        raw.push(0); // filter: none
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(0xffff).peekable();
    while let Some(block) = blocks.next() {
        z.push(u8::from(blocks.peek().is_none()));
        let len = block.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(block);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits, RGBA

    let mut out = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    for (kind, data) in [(b"IHDR", &ihdr), (b"IDAT", &z), (b"IEND", &Vec::new())] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in bytes {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

#[cfg(test)]
mod file_tests {
    use super::*;

    #[test]
    fn ico_lists_each_size_and_its_png() {
        let file = ico(&[16, 256]);
        assert_eq!(&file[..6], &[0, 0, 1, 0, 2, 0]);
        // The second entry is 256 × 256, written as 0, and points at a PNG.
        assert_eq!(&file[22..24], &[0, 0]);
        let at = u32::from_le_bytes(file[34..38].try_into().unwrap()) as usize;
        assert_eq!(&file[at..at + 4], &[0x89, b'P', b'N', b'G']);
        let len = u32::from_le_bytes(file[30..34].try_into().unwrap()) as usize;
        assert_eq!(at + len, file.len());
    }
}
