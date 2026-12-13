//! A module's face: its drawing and its controls, in face units. Each face has its own size (a
//! pedal is tall, an amp head wide); a renderer scales them all by the same factor, so modules
//! keep their proportions to each other. Nothing here knows how it is drawn.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub const fn pt(x: f32, y: f32) -> Point {
    Point { x, y }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: Point,
    pub max: Point,
}

impl Rect {
    pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self {
            min: pt(x0, y0),
            max: pt(x1, y1),
        }
    }

    /// A square of half-side `r` around `(x, y)`: where a knob of radius `r` sits.
    pub const fn around(x: f32, y: f32, r: f32) -> Self {
        Self::new(x - r, y - r, x + r, y + r)
    }

    pub fn center(&self) -> Point {
        pt(
            (self.min.x + self.max.x) / 2.0,
            (self.min.y + self.max.y) / 2.0,
        )
    }

    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }
}

/// How strongly a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// Outlines and the main lettering.
    Primary,
    /// Inner detail and secondary lettering.
    Secondary,
    /// Texture, barely there (grille cloth).
    Faint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    Small,
    Title,
}

/// One stroke of a face's drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Line(Point, Point, Ink),
    Rect {
        rect: Rect,
        radius: f32,
        ink: Ink,
    },
    Circle {
        center: Point,
        radius: f32,
        ink: Ink,
    },
    /// Parallel diagonal lines `spacing` apart, clipped to `rect`: grille cloth.
    Hatch {
        rect: Rect,
        spacing: f32,
        ink: Ink,
    },
    /// Centred on `at`.
    Text {
        at: Point,
        text: &'static str,
        size: TextSize,
        ink: Ink,
    },
}

/// The amp controls every archetype shares ([`amp_core::Controls`]). A face shows the ones its
/// original panel has; the others stay at their calibrated value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AmpControl {
    Gain,
    Bass,
    Mid,
    Treble,
    Presence,
    Master,
}

impl AmpControl {
    pub const ALL: [AmpControl; 6] = [
        AmpControl::Gain,
        AmpControl::Bass,
        AmpControl::Mid,
        AmpControl::Treble,
        AmpControl::Presence,
        AmpControl::Master,
    ];
}

/// What a control drives. Knobs are `0.0..=1.0` (the panel's 0–10), switches 0 or 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Binding {
    /// One of the chosen amp's knobs.
    Amp(AmpControl),
    /// Both channels of a 1959-style amp fed together.
    Jumped,
    PedalOn,
    PedalDrive,
    PedalTone,
    PedalLevel,
    CabOn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    /// A 0–10 knob; its radius is half the rect's width.
    Knob,
    /// A two-position switch.
    Toggle,
    /// A pedal's footswitch: a click flips its binding.
    Footswitch,
    /// A light showing its binding; not a control.
    Led,
    /// The amp model, with a menu of the archetypes.
    ModelSelect,
    /// The cabinet's IR file.
    IrSelect,
    /// Open the IR folder.
    OpenFolder,
    /// Read the IR folder again.
    Rescan,
    /// One line on the IR's state.
    IrStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Control {
    pub kind: ControlKind,
    /// As printed on the original panel.
    pub label: &'static str,
    pub rect: Rect,
    pub binding: Option<Binding>,
    /// The panel's knob turns the opposite way to its binding (the AC30's Cut against Presence).
    pub inverted: bool,
    /// Only the model has it, not the original panel: a renderer draws it fainter.
    pub added: bool,
}

impl Control {
    pub const fn knob(label: &'static str, x: f32, y: f32, r: f32, binding: Binding) -> Self {
        Self {
            kind: ControlKind::Knob,
            label,
            rect: Rect::around(x, y, r),
            binding: Some(binding),
            inverted: false,
            added: false,
        }
    }

    pub const fn inverted(self) -> Self {
        Self {
            inverted: true,
            ..self
        }
    }

    pub const fn added(self) -> Self {
        Self {
            added: true,
            ..self
        }
    }

    pub const fn widget(kind: ControlKind, label: &'static str, rect: Rect) -> Self {
        Self {
            kind,
            label,
            rect,
            binding: None,
            inverted: false,
            added: false,
        }
    }

    pub const fn bound(self, binding: Binding) -> Self {
        Self {
            binding: Some(binding),
            ..self
        }
    }

    /// The value shown on the face, from the binding's value.
    pub fn shown(&self, value: f32) -> f32 {
        if self.inverted { 1.0 - value } else { value }
    }

    /// The binding's value, from the value turned on the face. Its own inverse.
    pub fn stored(&self, shown: f32) -> f32 {
        self.shown(shown)
    }
}

/// A module's face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// Size in face units.
    pub width: f32,
    pub height: f32,
    pub drawing: &'static [Shape],
    pub controls: &'static [Control],
}

impl Face {
    /// Whether the face has a control for `binding`.
    pub fn binds(&self, binding: Binding) -> bool {
        self.controls.iter().any(|c| c.binding == Some(binding))
    }
}
