//! The plugin's interface as data, apart from any graphics library: the [`rack`] of slots, the
//! [`face`] primitives (shapes, controls, what each control drives) and every module's face in
//! [`faces`]. A renderer draws a [`Rack`] through a [`Host`], which owns the values; changing
//! the toolkit means writing a renderer, not touching this crate.

pub mod face;
pub mod faces;
pub mod rack;

use amp_core::Archetype;

pub use face::{AmpControl, Binding, Control, ControlKind, Face};
pub use rack::{ModuleKind, Rack, SLOTS};

/// Where a control the archetype's panel does not have stays: noon, where each archetype is
/// calibrated to sound typical of its amp.
pub const PINNED: f32 = 0.5;

/// The value the DSP gets for `control` of `archetype`: the knob's if the panel has it, else
/// [`PINNED`].
pub fn amp_value(archetype: Archetype, control: AmpControl, knob: f32) -> f32 {
    if faces::amp(archetype).binds(Binding::Amp(control)) {
        knob
    } else {
        PINNED
    }
}

/// What a renderer reads and changes. The plugin implements it over its host parameters.
pub trait Host {
    /// A binding's value: knobs `0.0..=1.0`, switches 0 or 1.
    fn value(&self, binding: Binding) -> f32;
    /// The value a double click brings back.
    fn default_value(&self, binding: Binding) -> f32;
    /// A gesture starts: the host records one undo step for begin, sets, end.
    fn begin(&mut self, binding: Binding);
    fn set(&mut self, binding: Binding, value: f32);
    fn end(&mut self, binding: Binding);

    fn archetype(&self) -> Archetype;
    fn set_archetype(&mut self, archetype: Archetype);

    fn rack(&self) -> Rack;
    fn set_rack(&mut self, rack: Rack);

    /// IR files to choose from, and the chosen one (empty: none).
    fn irs(&self) -> &[String];
    fn ir(&self) -> String;
    fn select_ir(&mut self, name: &str);
    fn rescan_irs(&mut self);
    fn open_ir_folder(&self);
    /// One line on the IR: loaded, failed, or where to put files.
    fn ir_status(&self) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_controls_are_pinned() {
        let twin = Archetype::AmericanClean;
        assert_eq!(amp_value(twin, AmpControl::Gain, 0.9), 0.9);
        assert_eq!(amp_value(twin, AmpControl::Master, 0.9), PINNED);
        assert_eq!(amp_value(twin, AmpControl::Presence, 0.1), PINNED);
        assert_eq!(
            amp_value(Archetype::BritishChime, AmpControl::Mid, 0.0),
            PINNED
        );
    }
}
