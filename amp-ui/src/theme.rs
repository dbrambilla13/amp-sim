//! The design system's tokens: colours, line widths and text sizes, apart from any graphics
//! library. Renderers map them to their own types; nothing draws with a colour that is not here.
//!
//! The look: white lines on black, one accent colour (amber) for lights, the value being changed
//! and the selection. `docs/DESIGN.md` («Design system») says where each token goes.

/// A colour as sRGB bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// Background of every surface.
pub const BLACK: Rgb = Rgb(0x00, 0x00, 0x00);
/// Main lines and text.
pub const WHITE: Rgb = Rgb(0xff, 0xff, 0xff);
/// Secondary lines and text, about 7:1 on black.
pub const GREY: Rgb = Rgb(0x9a, 0x9a, 0x9a);
/// Labels that stay readable but step back, such as the mini-map's other modules.
pub const MUTED: Rgb = Rgb(0x77, 0x77, 0x77);
/// Disabled controls and controls the original panel does not have.
pub const OFF: Rgb = Rgb(0x5a, 0x5a, 0x5a);
/// Borders of buttons and fields at rest.
pub const BORDER: Rgb = Rgb(0x55, 0x55, 0x55);
/// Cell borders and separators inside a face.
pub const DIM: Rgb = Rgb(0x44, 0x44, 0x44);
/// Rules between the bars of the window.
pub const RULE: Rgb = Rgb(0x33, 0x33, 0x33);
/// Texture, such as grille cloth, and the empty part of a meter.
pub const FAINT: Rgb = Rgb(0x2c, 0x2c, 0x2c);
/// The one accent: lights, values being changed, selection, a meter's level.
pub const ACCENT: Rgb = Rgb(0xe8, 0xb0, 0x4a);
/// Something is wrong: a meter at full scale, an audio error.
pub const ALERT: Rgb = Rgb(0xe0, 0x5a, 0x4a);
/// Something works, in a status line: audio running.
pub const OK: Rgb = Rgb(0x6c, 0xc0, 0x6c);

/// Line widths in points at a face's natural size; renderers scale them with the face.
pub mod line {
    /// Outlines of modules and controls.
    pub const NORMAL: f32 = 1.5;
    /// Fine detail: grille, scale ticks, separators.
    pub const FINE: f32 = 1.0;
}

/// Meters: a flat rectangle, empty in [`FAINT`] and filled in [`ACCENT`], [`ALERT`] at full scale.
pub mod meter {
    /// The bottom of the scale, in dBFS.
    pub const FLOOR_DB: f32 = -60.0;
    /// At or above this the level is drawn in [`super::ALERT`].
    pub const CLIP_DB: f32 = -0.1;
    /// How far a meter falls per frame, in dB, after a peak.
    pub const FALL_DB: f32 = 1.0;

    /// Where `level_db` sits on the scale, `0.0..=1.0`.
    pub fn fill(level_db: f32) -> f32 {
        ((level_db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
    }

    /// CPU load (1.0 is the whole time a buffer lasts) at or above which the CPU meter turns
    /// [`super::ALERT`]: close to a dropout.
    pub const LOAD_ALERT: f32 = 0.8;
    /// How far the CPU meter falls per frame after a peak, as a fraction of the budget.
    pub const LOAD_FALL: f32 = 0.01;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_scale_runs_from_the_floor_to_full_scale() {
        assert_eq!(meter::fill(-90.0), 0.0);
        assert_eq!(meter::fill(meter::FLOOR_DB), 0.0);
        assert!((meter::fill(-30.0) - 0.5).abs() < 1e-6);
        assert_eq!(meter::fill(0.0), 1.0);
        assert_eq!(meter::fill(6.0), 1.0);
    }
}
