//! Every module's face. Amp faces carry the original panel's controls, in its order and with its
//! names (references in comments only: the user-facing names are the archetypes').

use amp_core::Archetype;

use crate::face::{
    AmpControl::*, Binding, Control, ControlKind, FACE_W, Face, Ink, Rect, Shape, TextSize, pt,
};
use crate::rack::ModuleKind;

/// An amp's face is a stylised combo: a handle, the cabinet, the control panel with the knobs in
/// two rows of three, then the grille with the name plate (which picks the model), the speaker and
/// the power light.
const R: f32 = 16.0;
const COL: [f32; 3] = [52.0, 116.0, 180.0];
const ROW: [f32; 2] = [72.0, 138.0];

const fn amp_knob(label: &'static str, i: usize, control: crate::face::AmpControl) -> Control {
    Control::knob(label, COL[i % 3], ROW[i / 3], R, Binding::Amp(control))
}

/// The name plate on the grille.
const MODEL: Control = Control::widget(
    ControlKind::ModelSelect,
    "Model",
    Rect::new(34.0, 198.0, 198.0, 242.0),
);
const POWER: Control = Control::widget(
    ControlKind::Led,
    "Power",
    Rect::new(111.5, 357.5, 120.5, 366.5),
);

static AMP_DRAWING: [Shape; 7] = [
    // Handle and cabinet.
    Shape::Rect {
        rect: Rect::new(86.0, 8.0, 146.0, 20.0),
        radius: 6.0,
        ink: Ink::Primary,
    },
    Shape::Rect {
        rect: Rect::new(14.0, 22.0, FACE_W - 14.0, 374.0),
        radius: 12.0,
        ink: Ink::Primary,
    },
    // Control panel.
    Shape::Rect {
        rect: Rect::new(24.0, 36.0, FACE_W - 24.0, 182.0),
        radius: 3.0,
        ink: Ink::Secondary,
    },
    // Grille and speaker.
    Shape::Rect {
        rect: Rect::new(24.0, 190.0, FACE_W - 24.0, 350.0),
        radius: 3.0,
        ink: Ink::Secondary,
    },
    Shape::Circle {
        center: pt(116.0, 302.0),
        radius: 40.0,
        ink: Ink::Primary,
    },
    Shape::Circle {
        center: pt(116.0, 302.0),
        radius: 30.0,
        ink: Ink::Secondary,
    },
    Shape::Circle {
        center: pt(116.0, 302.0),
        radius: 13.0,
        ink: Ink::Primary,
    },
];

/// Reference: AC30 Top Boost (Volume, Treble, Bass, Cut, Master). No Mid: the 10k is fixed;
/// the Cut is Presence turned round.
static CHIME: [Control; 7] = [
    MODEL,
    amp_knob("Volume", 0, Gain),
    amp_knob("Treble", 1, Treble),
    amp_knob("Bass", 2, Bass),
    amp_knob("Cut", 3, Presence).inverted(),
    amp_knob("Master", 4, Master),
    POWER,
];

/// Reference: Twin Reverb, Vibrato channel (Volume, Treble, Middle, Bass). No Presence, no
/// master; reverb and vibrato are not modelled.
static CLEAN: [Control; 6] = [
    MODEL,
    amp_knob("Volume", 0, Gain),
    amp_knob("Treble", 1, Treble),
    amp_knob("Middle", 2, Mid),
    amp_knob("Bass", 3, Bass),
    POWER,
];

/// Reference: 1959 Super Lead (Presence, Bass, Middle, Treble, Volume I). No master; the
/// jumper cable feeds the normal channel too. Volume II comes later.
static CRUNCH: [Control; 8] = [
    MODEL,
    amp_knob("Presence", 0, Presence),
    amp_knob("Bass", 1, Bass),
    amp_knob("Middle", 2, Mid),
    amp_knob("Treble", 3, Treble),
    amp_knob("Volume I", 4, Gain),
    Control::widget(
        ControlKind::Toggle,
        "Jumper",
        Rect::new(166.0, 118.0, 194.0, 158.0),
    )
    .bound(Binding::Jumped),
    POWER,
];

/// Reference: JCM800 2203 (Presence, Bass, Middle, Treble, Master, Pre-amp).
static LEAD: [Control; 8] = [
    MODEL,
    amp_knob("Presence", 0, Presence),
    amp_knob("Bass", 1, Bass),
    amp_knob("Middle", 2, Mid),
    amp_knob("Treble", 3, Treble),
    amp_knob("Master", 4, Master),
    amp_knob("Pre-amp", 5, Gain),
    POWER,
];

/// Reference: Trainwreck Express (Volume, Treble, Middle, Bass, Presence, Master).
static BOUTIQUE: [Control; 8] = [
    MODEL,
    amp_knob("Volume", 0, Gain),
    amp_knob("Treble", 1, Treble),
    amp_knob("Middle", 2, Mid),
    amp_knob("Bass", 3, Bass),
    amp_knob("Presence", 4, Presence),
    amp_knob("Master", 5, Master),
    POWER,
];

/// Reference: 5150 lead channel (Pre Gain, Low, Mid, High, Post Gain, Presence). Resonance is
/// not modelled.
static MODERN: [Control; 8] = [
    MODEL,
    amp_knob("Pre Gain", 0, Gain),
    amp_knob("Low", 1, Bass),
    amp_knob("Mid", 2, Mid),
    amp_knob("High", 3, Treble),
    amp_knob("Post Gain", 4, Master),
    amp_knob("Presence", 5, Presence),
    POWER,
];

/// The face of `archetype`'s amp.
pub fn amp(archetype: Archetype) -> Face {
    let controls: &'static [Control] = match archetype {
        Archetype::BritishChime => &CHIME,
        Archetype::AmericanClean => &CLEAN,
        Archetype::BritishCrunch => &CRUNCH,
        Archetype::BritishLead => &LEAD,
        Archetype::BoutiqueCrunch => &BOUTIQUE,
        Archetype::ModernHighGain => &MODERN,
    };
    Face {
        drawing: &AMP_DRAWING,
        controls,
    }
}

/// A line under each archetype's name on its face: what the circuit is, without trademarks.
pub fn amp_subtitle(archetype: Archetype) -> &'static str {
    match archetype {
        Archetype::BritishChime => "Top Boost · EL84",
        Archetype::AmericanClean => "Vibrato channel · 6L6",
        Archetype::BritishCrunch => "Super Lead · EL34",
        Archetype::BritishLead => "Master Lead · EL34",
        Archetype::BoutiqueCrunch => "Express · EL34",
        Archetype::ModernHighGain => "Lead channel · 6L6",
    }
}

/// Reference: TS808 (Overdrive, Level, Tone, the check light and the switch).
static PEDAL_DRAWING: [Shape; 3] = [
    Shape::Rect {
        rect: Rect::new(38.0, 12.0, 194.0, 368.0),
        radius: 10.0,
        ink: Ink::Primary,
    },
    Shape::Text {
        at: pt(136.0, 38.0),
        text: "CHECK",
        size: TextSize::Small,
        ink: Ink::Secondary,
    },
    Shape::Text {
        at: pt(116.0, 218.0),
        text: "OVERDRIVE",
        size: TextSize::Title,
        ink: Ink::Primary,
    },
];

static PEDAL: [Control; 5] = [
    Control::widget(
        ControlKind::Led,
        "Check",
        Rect::new(98.0, 33.0, 108.0, 43.0),
    )
    .bound(Binding::PedalOn),
    Control::knob("Drive", 82.0, 92.0, 20.0, Binding::PedalDrive),
    Control::knob("Level", 150.0, 92.0, 20.0, Binding::PedalLevel),
    Control::knob("Tone", 116.0, 164.0, 15.0, Binding::PedalTone),
    Control::widget(
        ControlKind::Footswitch,
        "On",
        Rect::new(94.0, 296.0, 138.0, 340.0),
    )
    .bound(Binding::PedalOn),
];

static CAB_DRAWING: [Shape; 7] = [
    Shape::Rect {
        rect: Rect::new(26.0, 8.0, 206.0, 188.0),
        radius: 0.0,
        ink: Ink::Primary,
    },
    Shape::Circle {
        center: pt(116.0, 98.0),
        radius: 64.0,
        ink: Ink::Primary,
    },
    Shape::Circle {
        center: pt(116.0, 98.0),
        radius: 56.0,
        ink: Ink::Secondary,
    },
    Shape::Circle {
        center: pt(116.0, 98.0),
        radius: 40.0,
        ink: Ink::Secondary,
    },
    Shape::Circle {
        center: pt(116.0, 98.0),
        radius: 18.0,
        ink: Ink::Primary,
    },
    Shape::Circle {
        center: pt(116.0, 98.0),
        radius: 8.0,
        ink: Ink::Secondary,
    },
    Shape::Text {
        at: pt(116.0, 208.0),
        text: "CABINET IR",
        size: TextSize::Title,
        ink: Ink::Primary,
    },
];

static CAB: [Control; 5] = [
    Control::widget(
        ControlKind::IrSelect,
        "Impulse response",
        Rect::new(12.0, 236.0, 220.0, 266.0),
    ),
    Control::widget(
        ControlKind::OpenFolder,
        "Folder",
        Rect::new(12.0, 274.0, 112.0, 302.0),
    ),
    Control::widget(
        ControlKind::Rescan,
        "Rescan",
        Rect::new(120.0, 274.0, 220.0, 302.0),
    ),
    Control::widget(
        ControlKind::IrStatus,
        "",
        Rect::new(12.0, 306.0, 220.0, 322.0),
    ),
    Control::widget(
        ControlKind::Toggle,
        "On",
        Rect::new(102.0, 328.0, 130.0, 364.0),
    )
    .bound(Binding::CabOn),
];

/// The face of a module. For the amp, the chosen archetype's.
pub fn face(kind: ModuleKind, archetype: Archetype) -> Face {
    match kind {
        ModuleKind::Overdrive => Face {
            drawing: &PEDAL_DRAWING,
            controls: &PEDAL,
        },
        ModuleKind::Amp => amp(archetype),
        ModuleKind::Cab => Face {
            drawing: &CAB_DRAWING,
            controls: &CAB,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::{AmpControl, FACE_H};

    fn all_faces() -> Vec<Face> {
        let mut faces: Vec<Face> = Archetype::ALL.into_iter().map(amp).collect();
        faces.push(face(ModuleKind::Overdrive, Archetype::default()));
        faces.push(face(ModuleKind::Cab, Archetype::default()));
        faces
    }

    #[test]
    fn controls_fit_the_face() {
        for face in all_faces() {
            for c in face.controls {
                let r = c.rect;
                assert!(r.min.x >= 0.0 && r.max.x <= FACE_W, "{}", c.label);
                assert!(r.min.y >= 0.0 && r.max.y <= FACE_H, "{}", c.label);
                assert!(r.width() > 0.0 && r.height() > 0.0, "{}", c.label);
            }
        }
    }

    #[test]
    fn controls_do_not_overlap() {
        for face in all_faces() {
            for (i, a) in face.controls.iter().enumerate() {
                for b in &face.controls[i + 1..] {
                    let apart = a.rect.max.x <= b.rect.min.x
                        || b.rect.max.x <= a.rect.min.x
                        || a.rect.max.y <= b.rect.min.y
                        || b.rect.max.y <= a.rect.min.y;
                    assert!(apart, "{} and {}", a.label, b.label);
                }
            }
        }
    }

    #[test]
    fn every_amp_has_a_gain_and_each_control_once() {
        for archetype in Archetype::ALL {
            let face = amp(archetype);
            assert!(face.binds(Binding::Amp(AmpControl::Gain)));
            for control in AmpControl::ALL {
                let n = face
                    .controls
                    .iter()
                    .filter(|c| c.binding == Some(Binding::Amp(control)))
                    .count();
                assert!(n <= 1, "{archetype:?} {control:?}");
            }
        }
    }

    #[test]
    fn panels_follow_the_originals() {
        let labels = |a| -> Vec<&str> {
            amp(a)
                .controls
                .iter()
                .filter(|c| c.kind == ControlKind::Knob)
                .map(|c| c.label)
                .collect()
        };
        assert_eq!(
            labels(Archetype::BritishChime),
            ["Volume", "Treble", "Bass", "Cut", "Master"]
        );
        assert_eq!(
            labels(Archetype::AmericanClean),
            ["Volume", "Treble", "Middle", "Bass"]
        );
        assert_eq!(
            labels(Archetype::ModernHighGain),
            ["Pre Gain", "Low", "Mid", "High", "Post Gain", "Presence"]
        );
        // The Twin has neither Presence nor a master.
        let clean = amp(Archetype::AmericanClean);
        assert!(!clean.binds(Binding::Amp(AmpControl::Presence)));
        assert!(!clean.binds(Binding::Amp(AmpControl::Master)));
    }

    #[test]
    fn cut_is_presence_turned_round() {
        let cut = amp(Archetype::BritishChime)
            .controls
            .iter()
            .find(|c| c.label == "Cut")
            .copied()
            .unwrap();
        assert_eq!(cut.binding, Some(Binding::Amp(AmpControl::Presence)));
        assert!((cut.shown(0.2) - 0.8).abs() < 1e-6);
        assert!((cut.stored(cut.shown(0.3)) - 0.3).abs() < 1e-6);
    }
}
