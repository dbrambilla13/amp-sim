//! Draws [`amp_ui`]'s rack with egui: white lines on black, the signal left to right.
//!
//! Two views of one row of modules, with a camera between them:
//! - the **chain**: every module small and read-only; here the slots are arranged (move, remove,
//!   add) and a click on a module zooms into it. A chain wider than the window pans on x.
//! - the **module**: the camera zooms onto one module, which fills the view and is the only one
//!   shown; its controls work. ‹ › (or the arrow keys) slide along the chain to the next module,
//!   Chain (or Escape) zooms back out.
//!
//! Everything shown comes from `amp-ui`; everything changed goes through a [`Host`].

use amp_core::Archetype;
use amp_ui::face::{self, Ink, Shape, TextSize};
use amp_ui::{Binding, Control, ControlKind, Face, Host, ModuleKind, Rack, SLOTS, faces};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Key, Painter, PopupCloseBehavior, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

/// `amp_ui::theme`'s tokens as egui colours, and egui's own widgets in the same look.
pub mod theme {
    use amp_ui::theme::{self as t, Rgb};
    use egui::{Color32, Stroke, Visuals};

    const fn c(rgb: Rgb) -> Color32 {
        Color32::from_rgb(rgb.0, rgb.1, rgb.2)
    }

    pub const BLACK: Color32 = c(t::BLACK);
    pub const WHITE: Color32 = c(t::WHITE);
    pub const GREY: Color32 = c(t::GREY);
    pub const MUTED: Color32 = c(t::MUTED);
    pub const OFF: Color32 = c(t::OFF);
    pub const BORDER: Color32 = c(t::BORDER);
    pub const DIM: Color32 = c(t::DIM);
    pub const RULE: Color32 = c(t::RULE);
    pub const FAINT: Color32 = c(t::FAINT);
    pub const ACCENT: Color32 = c(t::ACCENT);
    pub const ALERT: Color32 = c(t::ALERT);
    pub const OK: Color32 = c(t::OK);

    /// egui's own widgets (sliders, menus, buttons) in the same look.
    pub fn apply(ctx: &egui::Context) {
        let mut v = Visuals::dark();
        v.panel_fill = BLACK;
        v.window_fill = BLACK;
        v.extreme_bg_color = BLACK;
        v.window_stroke = Stroke::new(t::line::FINE, WHITE);
        v.override_text_color = Some(WHITE);
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(t::line::FINE, BLACK);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.bg_fill = BLACK;
            w.weak_bg_fill = BLACK;
        }
        v.widgets.inactive.bg_stroke = Stroke::new(t::line::FINE, BORDER);
        v.widgets.hovered.bg_stroke = Stroke::new(t::line::FINE, WHITE);
        v.widgets.active.bg_stroke = Stroke::new(t::line::FINE, ACCENT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(t::line::FINE, DIM);
        ctx.set_visuals(v);
    }
}

use theme::{ACCENT, BLACK, BORDER, DIM, FAINT, GREY, MUTED, OFF, RULE, WHITE};

/// The bar above the stage (screen pixels).
const NAV_H: f32 = 40.0;
/// In chain units: jack, wire, an empty slot, the slot bar above each module.
const JACK_W: f32 = 30.0;
const WIRE_W: f32 = 24.0;
const EMPTY_W: f32 = 110.0;
const EMPTY_H: f32 = 180.0;
const SLOT_BAR: f32 = 40.0;
/// The chain is drawn between these scales; past the window it pans.
const CHAIN_SCALE: (f32, f32) = (0.3, 0.75);
/// How much of the stage a zoomed module may fill, and how far it may grow.
const ZOOM_FILL: (f32, f32) = (0.92, 0.86);
const ZOOM_MAX: f32 = 3.0;
const ZOOM_TIME: f32 = 0.28;
/// Knob turn: -135° to +135° from the top.
const SWEEP: f32 = 270.0;
/// Pixels of vertical drag for the whole range; Shift is four times finer.
const DRAG_RANGE: f32 = 160.0;

/// A good size for the rack's part of the window: the chain at a readable scale, and room to
/// zoom a pedal to more than its own size.
pub fn natural_size() -> Vec2 {
    vec2(1120.0, 500.0)
}

/// What the view remembers between frames.
#[derive(Clone, Copy, Default)]
struct View {
    /// The slot zoomed into.
    focus: Option<usize>,
    /// The last one, for zooming out.
    last: usize,
    /// Pan of the chain view, in chain units.
    pan: f32,
}

/// One row of the chain: where each piece sits, in chain units, x from the input jack.
struct Layout {
    /// Left edge and size of each slot (a module's face, or an empty slot).
    slots: [(f32, Vec2); SLOTS],
    /// Left edges of the wires.
    wires: [f32; SLOTS + 1],
    out_jack: f32,
    width: f32,
    /// The tallest slot.
    height: f32,
}

impl Layout {
    fn new(rack: &Rack, archetype: Archetype) -> Self {
        let mut x = JACK_W;
        let mut slots = [(0.0, Vec2::ZERO); SLOTS];
        let mut wires = [0.0; SLOTS + 1];
        let mut height: f32 = EMPTY_H;
        for (slot, entry) in slots.iter_mut().enumerate() {
            wires[slot] = x;
            x += WIRE_W;
            let size = match rack.get(slot) {
                Some(kind) => {
                    let f = faces::face(kind, archetype);
                    vec2(f.width, f.height)
                }
                None => vec2(EMPTY_W, EMPTY_H),
            };
            height = height.max(size.y);
            *entry = (x, size);
            x += size.x;
        }
        wires[SLOTS] = x;
        x += WIRE_W;
        Self {
            slots,
            wires,
            out_jack: x,
            width: x + JACK_W,
            height,
        }
    }

    fn center_x(&self, slot: usize) -> f32 {
        let (x, size) = self.slots[slot];
        x + size.x / 2.0
    }
}

/// Chain units to screen: `cam` (in units) lands on the stage's centre.
#[derive(Clone, Copy)]
struct Camera {
    center: Pos2,
    cam: Vec2,
    scale: f32,
}

impl Camera {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.center + (vec2(x, y) - self.cam) * self.scale
    }
    /// The transform for a face whose top left is at `(x, y)` in units.
    fn face(&self, x: f32, y: f32) -> Xf {
        Xf {
            origin: self.p(x, y),
            scale: self.scale,
        }
    }
}

/// Face units to screen.
#[derive(Clone, Copy)]
struct Xf {
    origin: Pos2,
    scale: f32,
}

impl Xf {
    fn p(&self, p: face::Point) -> Pos2 {
        self.origin + vec2(p.x, p.y) * self.scale
    }
    fn r(&self, r: face::Rect) -> Rect {
        Rect::from_min_max(self.p(r.min), self.p(r.max))
    }
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }
    fn stroke(&self, ink: Ink) -> Stroke {
        match ink {
            Ink::Primary => Stroke::new(self.s(amp_ui::theme::line::NORMAL), WHITE),
            Ink::Secondary => Stroke::new(self.s(amp_ui::theme::line::FINE), GREY),
            Ink::Faint => Stroke::new(self.s(amp_ui::theme::line::FINE), FAINT),
        }
    }
    fn font(&self, size: f32) -> FontId {
        FontId::proportional(self.s(size))
    }
}

/// How a face is drawn: with which painter (its opacity and clip) and whether it takes input.
struct Draw {
    p: Painter,
    editable: bool,
}

/// Draw the rack in the space `ui` has left and apply what the musician does.
pub fn rack(ui: &mut Ui, host: &mut dyn Host) {
    let id = ui.id().with("amp-ui-rack");
    let mut view: View = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let rack = host.rack();
    // A slot emptied since the last frame cannot stay zoomed.
    if view.focus.is_some_and(|s| rack.get(s).is_none()) {
        view.focus = None;
    }
    let layout = Layout::new(&rack, host.archetype());

    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let nav = Rect::from_min_size(area.min, vec2(area.width(), NAV_H));
    let stage = Rect::from_min_max(pos2(area.left(), nav.bottom()), area.max);

    // The chain view's camera.
    let fit = (stage.width() / layout.width).min(stage.height() / (layout.height + SLOT_BAR));
    let s0 = fit.clamp(CHAIN_SCALE.0, CHAIN_SCALE.1);
    let spare = (layout.width - stage.width() / s0).max(0.0) / 2.0;
    view.pan = view.pan.clamp(-spare, spare);
    let cam0 = vec2(layout.width / 2.0 + view.pan, -SLOT_BAR / 2.0);

    // The module view's camera, sliding between modules.
    let target = view.focus.unwrap_or(view.last);
    let size = layout.slots[target].1;
    let s1_target = (stage.width() * ZOOM_FILL.0 / size.x)
        .min(stage.height() * ZOOM_FILL.1 / size.y)
        .min(ZOOM_MAX);
    let ctx = ui.ctx().clone();
    let s1 = ctx.animate_value_with_time(id.with("s1"), s1_target, ZOOM_TIME);
    let cam1_x = ctx.animate_value_with_time(id.with("x1"), layout.center_x(target), ZOOM_TIME);
    let t = ctx.animate_bool_with_time(id.with("zoom"), view.focus.is_some(), ZOOM_TIME);
    let sliding = (cam1_x - layout.center_x(target)).abs() > 0.5;

    let camera = Camera {
        center: stage.center(),
        cam: cam0 + (vec2(cam1_x, 0.0) - cam0) * t,
        scale: s0 * (s1 / s0).powf(t),
    };
    let chain_live = t == 0.0;
    let module_live = t == 1.0 && !sliding;

    // Pan a wide chain with the wheel or by dragging the empty stage.
    if chain_live && spare > 0.0 {
        let response = ui.interact(stage, id.with("pan"), Sense::drag());
        let wheel = if response.hovered() {
            ui.input(|i| i.smooth_scroll_delta)
        } else {
            Vec2::ZERO
        };
        let delta = response.drag_delta().x + wheel.x + wheel.y;
        view.pan = (view.pan - delta / s0).clamp(-spare, spare);
    }

    let painter = ui.painter_at(stage);
    // The wiring belongs to the chain view.
    if t < 1.0 {
        let mut p = painter.clone();
        p.multiply_opacity(1.0 - t);
        wiring(&p, &camera, &layout);
    }

    let mut new_view = view;
    for slot in 0..SLOTS {
        let (x, size) = layout.slots[slot];
        // In the module view only the module being edited shows; one the camera leaves fades.
        let near = 1.0 - ((layout.center_x(slot) - cam1_x).abs() / (size.x * 0.5)).min(1.0);
        let opacity = (1.0 - t).max(near * t);
        if opacity <= 0.0 {
            continue;
        }
        let mut p = painter.clone();
        p.multiply_opacity(opacity);
        let top = -size.y / 2.0;
        let slot_id = id.with(("slot", slot));
        match rack.get(slot) {
            Some(kind) => {
                let xf = camera.face(x, top);
                let block = Rect::from_min_size(xf.origin, size * camera.scale);
                if chain_live {
                    if let Some(rack) =
                        slot_bar(ui, &p, &camera, &layout, &rack, slot, kind, slot_id)
                    {
                        host.set_rack(rack);
                        continue;
                    }
                    let response = ui
                        .interact(block, slot_id.with("open"), Sense::click())
                        .on_hover_text("Click to edit");
                    if response.hovered() {
                        p.rect_stroke(
                            block.expand(6.0),
                            CornerRadius::same(2),
                            Stroke::new(1.0_f32, ACCENT),
                            StrokeKind::Outside,
                        );
                    }
                    if response.clicked() {
                        new_view.focus = Some(slot);
                        new_view.last = slot;
                    }
                }
                let editable = module_live && view.focus == Some(slot);
                let face = faces::face(kind, host.archetype());
                draw_face(ui, host, &Draw { p, editable }, xf, &face, slot_id);
            }
            None => {
                if t < 1.0 {
                    let cell = Rect::from_min_size(camera.p(x, top), size * camera.scale);
                    if let Some(rack) = empty(ui, &p, chain_live, cell, &rack, slot, slot_id) {
                        host.set_rack(rack);
                    }
                }
            }
        }
    }

    // The bar over the stage, and the keys.
    nav_bar(ui, host, nav, &rack, &mut new_view, t, id);
    if module_live {
        let (escape, left, right) = ui.input(|i| {
            (
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });
        if escape {
            new_view.focus = None;
        } else if let Some(slot) = view.focus {
            let next = if left {
                neighbour(&rack, slot, -1)
            } else if right {
                neighbour(&rack, slot, 1)
            } else {
                None
            };
            if let Some(next) = next {
                new_view.focus = Some(next);
                new_view.last = next;
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(id, new_view));
}

/// The nearest occupied slot from `slot` in direction `step`.
fn neighbour(rack: &Rack, slot: usize, step: isize) -> Option<usize> {
    let mut s = slot;
    loop {
        s = s.checked_add_signed(step).filter(|&s| s < SLOTS)?;
        if rack.get(s).is_some() {
            return Some(s);
        }
    }
}

fn wiring(p: &Painter, camera: &Camera, layout: &Layout) {
    let s = camera.scale;
    let stroke = Stroke::new(1.2_f32, GREY);
    for &x in &layout.wires {
        let a = camera.p(x + 2.0, 0.0);
        let b = camera.p(x + WIRE_W - 2.0, 0.0);
        p.line_segment([a, b], stroke);
        p.line_segment([b, b + vec2(-5.0, -4.0)], stroke);
        p.line_segment([b, b + vec2(-5.0, 4.0)], stroke);
    }
    for (x, label) in [(0.0, "IN"), (layout.out_jack, "OUT")] {
        let c = camera.p(x + JACK_W / 2.0, 0.0);
        let r = (11.0 * s).max(6.0);
        p.circle_stroke(c, r, Stroke::new(1.5_f32, WHITE));
        p.circle_filled(c, (4.0 * s).max(2.0), WHITE);
        p.text(
            c + vec2(0.0, r + 10.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(10.0),
            GREY,
        );
    }
}

/// The bar over a module in the chain view: number, family, move and remove. Returns the new
/// rack when one of them was clicked.
#[allow(clippy::too_many_arguments)]
fn slot_bar(
    ui: &mut Ui,
    p: &Painter,
    camera: &Camera,
    layout: &Layout,
    rack: &Rack,
    slot: usize,
    kind: ModuleKind,
    id: Id,
) -> Option<Rack> {
    let (x, size) = layout.slots[slot];
    let top = -size.y / 2.0;
    let y = camera.p(0.0, top - SLOT_BAR / 2.0).y;
    let left = camera.p(x, 0.0).x;
    let right = camera.p(x + size.x, 0.0).x;
    p.text(
        pos2(left, y),
        Align2::LEFT_CENTER,
        format!("{:02}", slot + 1),
        FontId::monospace(10.0),
        GREY,
    );
    p.text(
        pos2(left + 22.0, y),
        Align2::LEFT_CENTER,
        kind.family().to_uppercase(),
        FontId::proportional(10.0),
        GREY,
    );
    let button =
        |i: f32| Rect::from_center_size(pos2(right - 11.0 - 26.0 * i, y), Vec2::splat(22.0));
    let mut rack = *rack;
    let removable = kind.removable();
    let hint = if removable {
        "Remove"
    } else {
        "The amp stays in the rack"
    };
    let buttons = [
        (2.0, Icon::Left, rack.can_move(slot, -1), "Move left"),
        (1.0, Icon::Right, rack.can_move(slot, 1), "Move right"),
        (0.0, Icon::Remove, removable, hint),
    ];
    for (i, icon, enabled, hint) in buttons {
        if icon_button(ui, p, button(i), id.with(i as u8), icon, enabled, hint) {
            let changed = match icon {
                Icon::Left => rack.move_by(slot, -1),
                Icon::Right => rack.move_by(slot, 1),
                Icon::Remove => rack.remove(slot),
            };
            return changed.then_some(rack);
        }
    }
    None
}

#[derive(Clone, Copy)]
enum Icon {
    Left,
    Right,
    Remove,
}

/// A small square button with a drawn icon. Returns whether it was clicked.
fn icon_button(
    ui: &mut Ui,
    p: &Painter,
    rect: Rect,
    id: Id,
    icon: Icon,
    enabled: bool,
    hint: &str,
) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let colour = if !enabled {
        OFF
    } else if response.hovered() {
        ACCENT
    } else {
        WHITE
    };
    let edge = if enabled { BORDER } else { DIM };
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    let c = rect.center();
    let u = rect.width() / 7.0;
    let stroke = Stroke::new(1.5_f32, colour);
    let lines: &[[Vec2; 2]] = match icon {
        Icon::Left => &[
            [vec2(1.0, -2.0), vec2(-1.0, 0.0)],
            [vec2(-1.0, 0.0), vec2(1.0, 2.0)],
        ],
        Icon::Right => &[
            [vec2(-1.0, -2.0), vec2(1.0, 0.0)],
            [vec2(1.0, 0.0), vec2(-1.0, 2.0)],
        ],
        Icon::Remove => &[
            [vec2(-2.0, -2.0), vec2(2.0, 2.0)],
            [vec2(2.0, -2.0), vec2(-2.0, 2.0)],
        ],
    };
    for [a, b] in lines {
        p.line_segment([c + *a * u, c + *b * u], stroke);
    }
    let response = response.on_hover_text(hint);
    enabled && response.clicked()
}

/// An outlined button with a label. Returns whether it was clicked.
fn label_button(ui: &mut Ui, p: &Painter, rect: Rect, id: Id, label: &str, font: FontId) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let edge = if response.hovered() { WHITE } else { BORDER };
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, WHITE);
    response.clicked()
}

/// The bar over the stage: a hint in the chain view; in the module view, the way back, a map of
/// the chain, the module's name and the way to its neighbours.
fn nav_bar(ui: &mut Ui, host: &dyn Host, nav: Rect, rack: &Rack, view: &mut View, t: f32, id: Id) {
    let p = ui.painter_at(nav);
    let y = nav.center().y;
    p.line_segment(
        [nav.left_bottom(), nav.right_bottom()],
        Stroke::new(1.0_f32, RULE),
    );
    if t < 1.0 {
        let mut p = p.clone();
        p.multiply_opacity(1.0 - t);
        p.text(
            pos2(nav.left(), y),
            Align2::LEFT_CENTER,
            "CHAIN  ·  click a module to edit it",
            FontId::proportional(11.0),
            GREY,
        );
    }
    let Some(slot) = view.focus.filter(|_| t > 0.0) else {
        return;
    };
    let mut p = p;
    p.multiply_opacity(t);
    let font = FontId::proportional(11.0);
    let back = Rect::from_min_size(pos2(nav.left(), y - 14.0), vec2(84.0, 28.0));
    if label_button(ui, &p, back, id.with("back"), "‹  CHAIN", font.clone()) {
        view.focus = None;
        return;
    }
    // The chain in miniature: one box per slot, the one being edited filled.
    let mut x = back.right() + 18.0;
    for s in 0..SLOTS {
        let w = match rack.get(s) {
            Some(ModuleKind::Amp) => 34.0,
            Some(ModuleKind::Cab) => 18.0,
            Some(ModuleKind::Overdrive) => 11.0,
            None => 8.0,
        };
        let r = Rect::from_min_size(pos2(x, y - 7.0), vec2(w, 14.0));
        if rack.get(s).is_some()
            && s != slot
            && ui
                .interact(r, id.with(("map", s)), Sense::click())
                .clicked()
        {
            view.focus = Some(s);
            view.last = s;
        }
        if s == slot {
            p.rect_filled(r, CornerRadius::ZERO, ACCENT);
        } else {
            let edge = if rack.get(s).is_some() { MUTED } else { DIM };
            p.rect_stroke(
                r,
                CornerRadius::ZERO,
                Stroke::new(1.0_f32, edge),
                StrokeKind::Inside,
            );
        }
        x += w + 5.0;
    }
    let kind = rack.get(slot);
    let name = match kind {
        Some(ModuleKind::Amp) => host.archetype().display_name(),
        Some(k) => k.display_name(),
        None => "",
    };
    let family = kind.map_or("", ModuleKind::family).to_uppercase();
    p.text(
        pos2(x + 12.0, y),
        Align2::LEFT_CENTER,
        format!("{:02} · {family} · {name}", slot + 1),
        FontId::monospace(11.0),
        GREY,
    );
    // Neighbours.
    let label = |s: usize| {
        let family = rack.get(s).map_or("", ModuleKind::family).to_uppercase();
        format!("{:02} {family}", s + 1)
    };
    let mut right = nav.right();
    if let Some(s) = neighbour(rack, slot, 1) {
        let r = Rect::from_min_max(pos2(right - 96.0, y - 14.0), pos2(right, y + 14.0));
        let text = format!("{}  ›", label(s));
        if label_button(ui, &p, r, id.with("next"), &text, font.clone()) {
            view.focus = Some(s);
            view.last = s;
        }
        right = r.left() - 8.0;
    }
    if let Some(s) = neighbour(rack, slot, -1) {
        let r = Rect::from_min_max(pos2(right - 96.0, y - 14.0), pos2(right, y + 14.0));
        let text = format!("‹  {}", label(s));
        if label_button(ui, &p, r, id.with("prev"), &text, font) {
            view.focus = Some(s);
            view.last = s;
        }
    }
}

fn draw_face(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, face: &Face, id: Id) {
    let p = &d.p;
    for shape in face.drawing {
        match *shape {
            Shape::Line(a, b, ink) => {
                p.line_segment([xf.p(a), xf.p(b)], xf.stroke(ink));
            }
            Shape::Rect { rect, radius, ink } => {
                p.rect_stroke(
                    xf.r(rect),
                    CornerRadius::same(xf.s(radius).round().min(255.0) as u8),
                    xf.stroke(ink),
                    StrokeKind::Middle,
                );
            }
            Shape::Circle {
                center,
                radius,
                ink,
            } => {
                p.circle_stroke(xf.p(center), xf.s(radius), xf.stroke(ink));
            }
            Shape::Hatch { rect, spacing, ink } => {
                let r = xf.r(rect);
                let clip = p.with_clip_rect(r.intersect(p.clip_rect()));
                let step = xf.s(spacing).max(2.0);
                let mut x = r.left() - r.height();
                while x < r.right() {
                    clip.line_segment(
                        [pos2(x, r.top()), pos2(x + r.height(), r.bottom())],
                        xf.stroke(ink),
                    );
                    x += step;
                }
            }
            Shape::Text {
                at,
                text,
                size,
                ink,
            } => {
                let px = match size {
                    TextSize::Title => 15.0,
                    TextSize::Small => 9.5,
                };
                let colour = match ink {
                    Ink::Primary => WHITE,
                    Ink::Secondary => GREY,
                    Ink::Faint => FAINT,
                };
                p.text(xf.p(at), Align2::CENTER_CENTER, text, xf.font(px), colour);
            }
        }
    }
    for (i, control) in face.controls.iter().enumerate() {
        let id = id.with(("control", i));
        match control.kind {
            ControlKind::Knob => knob(ui, host, d, xf, control, id),
            ControlKind::Toggle => toggle(ui, host, d, xf, control, id),
            ControlKind::Footswitch => footswitch(ui, host, d, xf, control, id),
            ControlKind::Led => led(host, d, xf, control),
            ControlKind::ModelSelect => model_select(ui, host, d, xf, control, id),
            ControlKind::IrSelect => ir_select(ui, host, d, xf, control, id),
            ControlKind::OpenFolder => {
                if text_button(ui, d, xf, control, id) {
                    host.open_ir_folder();
                }
            }
            ControlKind::Rescan => {
                if text_button(ui, d, xf, control, id) {
                    host.rescan_irs();
                }
            }
            ControlKind::IrStatus => {
                let rect = xf.r(control.rect);
                p.with_clip_rect(rect.intersect(p.clip_rect())).text(
                    rect.left_center(),
                    Align2::LEFT_CENTER,
                    host.ir_status(),
                    xf.font(9.5),
                    GREY,
                );
            }
        }
    }
}

/// The interaction of a control, or none when the face is only shown.
fn interact(ui: &mut Ui, d: &Draw, rect: Rect, id: Id, sense: Sense) -> Option<Response> {
    d.editable.then(|| ui.interact(rect, id, sense))
}

/// The control's label under it, or `value` in the accent while it changes. Smaller controls get
/// smaller lettering, so neighbours' labels do not meet.
fn caption(d: &Draw, xf: Xf, rect: Rect, label: &str, value: Option<f32>, ink: Color32) {
    let size = (rect.width() / xf.scale * 0.3).clamp(9.5, 11.0);
    let at = pos2(rect.center().x, rect.bottom() + xf.s(size + 1.0));
    match value {
        Some(v) => d.p.text(
            at,
            Align2::CENTER_CENTER,
            format!("{:.1}", v * 10.0),
            FontId::monospace(xf.s(size)),
            ACCENT,
        ),
        None => d.p.text(
            at,
            Align2::CENTER_CENTER,
            label.to_uppercase(),
            xf.font(size),
            ink,
        ),
    };
}

fn gesture(host: &mut dyn Host, binding: Binding, value: f32) {
    host.begin(binding);
    host.set(binding, value);
    host.end(binding);
}

fn knob(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = interact(ui, d, rect.expand(xf.s(6.0)), id, Sense::click_and_drag());
    let mut shown = control.shown(host.value(binding));
    let mut busy = false;
    if let Some(response) = &response {
        if response.drag_started() {
            host.begin(binding);
        }
        if response.dragged() {
            let range = if ui.input(|i| i.modifiers.shift) {
                DRAG_RANGE * 4.0
            } else {
                DRAG_RANGE
            };
            shown = (shown - response.drag_delta().y / range).clamp(0.0, 1.0);
            host.set(binding, control.stored(shown));
        }
        if response.drag_stopped() {
            host.end(binding);
        }
        if response.double_clicked() {
            let default = host.default_value(binding);
            gesture(host, binding, default);
            shown = control.shown(default);
        }
        busy = response.dragged() || response.hovered();
    }

    // A knob the original panel lacks is drawn a step fainter.
    let (main, minor) = if control.added {
        (GREY, DIM)
    } else {
        (WHITE, GREY)
    };
    let p = &d.p;
    let c = rect.center();
    let r = rect.width() / 2.0;
    let angle = |v: f32| (-90.0 - SWEEP / 2.0 + v * SWEEP).to_radians();
    let at = |a: f32, dist: f32| c + vec2(a.cos(), a.sin()) * dist;
    for i in 0..=10 {
        let a = angle(i as f32 / 10.0);
        let long = if i % 5 == 0 { 6.0 } else { 4.0 };
        p.line_segment(
            [at(a, r + xf.s(2.0)), at(a, r + xf.s(long))],
            Stroke::new(xf.s(1.2), minor),
        );
    }
    let ring = if busy { ACCENT } else { main };
    p.circle_stroke(c, r, Stroke::new(xf.s(1.5), ring));
    p.circle_stroke(c, (r - xf.s(7.0)).max(1.0), Stroke::new(xf.s(1.0), minor));
    p.line_segment(
        [c, at(angle(shown), r - xf.s(4.0))],
        Stroke::new(xf.s(2.0), main),
    );
    caption(d, xf, rect, control.label, busy.then_some(shown), main);
    if let Some(response) = response {
        let hint = "Drag up or down (Shift: finer). Double-click: back to default.";
        if control.added {
            response.on_hover_text(format!("Not on the original panel. {hint}"));
        } else {
            response.on_hover_text(hint);
        }
    }
}

fn toggle(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = interact(ui, d, rect, id, Sense::click());
    if response.as_ref().is_some_and(Response::clicked) {
        let on = host.value(binding) > 0.5;
        gesture(host, binding, if on { 0.0 } else { 1.0 });
    }
    let on = host.value(binding) > 0.5;
    let p = &d.p;
    let body = rect.shrink2(vec2(xf.s(6.0), xf.s(2.0)));
    let edge = if response.as_ref().is_some_and(Response::hovered) {
        ACCENT
    } else {
        WHITE
    };
    p.rect_stroke(
        body,
        CornerRadius::same(2),
        Stroke::new(xf.s(1.5), edge),
        StrokeKind::Inside,
    );
    let half = body.height() / 2.0;
    let lever = if on {
        Rect::from_min_max(body.min, pos2(body.max.x, body.min.y + half))
    } else {
        Rect::from_min_max(pos2(body.min.x, body.min.y + half), body.max)
    };
    p.rect_filled(lever.shrink(xf.s(3.0)), CornerRadius::ZERO, WHITE);
    caption(d, xf, rect, control.label, None, WHITE);
}

fn footswitch(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = interact(ui, d, rect, id, Sense::click());
    if response.as_ref().is_some_and(Response::clicked) {
        let on = host.value(binding) > 0.5;
        gesture(host, binding, if on { 0.0 } else { 1.0 });
    }
    let c = rect.center();
    let edge = if response.as_ref().is_some_and(Response::hovered) {
        ACCENT
    } else {
        WHITE
    };
    d.p.circle_stroke(c, rect.width() / 2.0, Stroke::new(xf.s(1.5), edge));
    d.p.circle_stroke(c, rect.width() / 3.4, Stroke::new(xf.s(1.5), WHITE));
}

fn led(host: &dyn Host, d: &Draw, xf: Xf, control: &Control) {
    let rect = xf.r(control.rect);
    let lit = control.binding.is_none_or(|b| host.value(b) > 0.5);
    let r = rect.width() / 2.0;
    if lit {
        d.p.circle_filled(rect.center(), r, ACCENT);
    } else {
        d.p.circle_stroke(rect.center(), r, Stroke::new(xf.s(1.2), GREY));
    }
}

/// An outlined button with the control's label. Returns whether it was clicked.
fn text_button(ui: &mut Ui, d: &Draw, xf: Xf, control: &Control, id: Id) -> bool {
    let rect = xf.r(control.rect);
    let response = interact(ui, d, rect, id, Sense::click());
    let edge = if response.as_ref().is_some_and(Response::hovered) {
        WHITE
    } else {
        BORDER
    };
    d.p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    d.p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        control.label.to_uppercase(),
        xf.font(9.5),
        WHITE,
    );
    response.is_some_and(|r| r.clicked())
}

/// A field that opens a menu below it, when the face is editable.
fn menu_field(
    ui: &mut Ui,
    d: &Draw,
    xf: Xf,
    rect: Rect,
    id: Id,
    draw: impl FnOnce(&Painter, Rect),
    menu: impl FnOnce(&mut Ui),
) {
    let response = interact(ui, d, rect, id, Sense::click());
    let popup = id.with("menu");
    if response.as_ref().is_some_and(Response::clicked) {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = response.is_some() && ui.memory(|m| m.is_popup_open(popup));
    let edge = if open || response.as_ref().is_some_and(Response::hovered) {
        ACCENT
    } else {
        WHITE
    };
    let p = &d.p;
    p.rect_filled(rect, CornerRadius::same(2), BLACK);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(xf.s(1.5), edge),
        StrokeKind::Inside,
    );
    draw(p, rect);
    // The chevron.
    let c = pos2(rect.right() - xf.s(12.0), rect.center().y);
    let u = xf.s(3.5);
    let stroke = Stroke::new(xf.s(1.4), WHITE);
    p.line_segment([c + vec2(-u, -u / 2.0), c + vec2(0.0, u / 2.0)], stroke);
    p.line_segment([c + vec2(0.0, u / 2.0), c + vec2(u, -u / 2.0)], stroke);
    if let Some(response) = response {
        egui::popup_below_widget(
            ui,
            popup,
            &response,
            PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(rect.width());
                menu(ui);
            },
        );
    }
}

fn model_select(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, control: &Control, id: Id) {
    let rect = xf.r(control.rect);
    let current = host.archetype();
    let mut chosen = None;
    menu_field(
        ui,
        d,
        xf,
        rect,
        id,
        |p, rect| {
            let x = rect.center().x - xf.s(6.0);
            p.text(
                pos2(x, rect.center().y - xf.s(7.0)),
                Align2::CENTER_CENTER,
                current.display_name().to_uppercase(),
                xf.font(13.0),
                WHITE,
            );
            p.text(
                pos2(x, rect.center().y + xf.s(10.0)),
                Align2::CENTER_CENTER,
                faces::amp_subtitle(current),
                FontId::monospace(xf.s(9.5)),
                GREY,
            );
        },
        |ui| {
            for archetype in Archetype::ALL {
                if ui
                    .selectable_label(archetype == current, archetype.display_name())
                    .clicked()
                {
                    chosen = Some(archetype);
                }
            }
        },
    );
    if let Some(archetype) = chosen.filter(|a| *a != current) {
        host.set_archetype(archetype);
    }
}

const NO_IR: &str = "None";

fn ir_select(ui: &mut Ui, host: &mut dyn Host, d: &Draw, xf: Xf, control: &Control, id: Id) {
    let rect = xf.r(control.rect);
    d.p.text(
        pos2(rect.left(), rect.top() - xf.s(8.0)),
        Align2::LEFT_CENTER,
        control.label.to_uppercase(),
        xf.font(9.5),
        GREY,
    );
    let current = host.ir();
    let shown = if current.is_empty() {
        NO_IR.to_owned()
    } else {
        current.clone()
    };
    let irs = host.irs().to_vec();
    let mut chosen = None;
    menu_field(
        ui,
        d,
        xf,
        rect,
        id,
        |p, rect| {
            let text = rect.shrink2(vec2(xf.s(8.0), 0.0));
            let text = Rect::from_min_max(text.min, pos2(text.max.x - xf.s(18.0), text.max.y));
            p.with_clip_rect(text.intersect(p.clip_rect())).text(
                text.left_center(),
                Align2::LEFT_CENTER,
                &shown,
                FontId::monospace(xf.s(11.0)),
                WHITE,
            );
        },
        |ui| {
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    if ui.selectable_label(current.is_empty(), NO_IR).clicked() {
                        chosen = Some(String::new());
                    }
                    for name in &irs {
                        if ui.selectable_label(*name == current, name).clicked() {
                            chosen = Some(name.clone());
                        }
                    }
                });
        },
    );
    if let Some(name) = chosen.filter(|n| *n != current) {
        host.select_ir(&name);
    }
}

/// An empty slot: a dashed box with a + that offers the modules that can go there. Returns the
/// new rack when one was added.
fn empty(
    ui: &mut Ui,
    p: &Painter,
    live: bool,
    cell: Rect,
    rack: &Rack,
    slot: usize,
    id: Id,
) -> Option<Rack> {
    let addable = ModuleKind::ALL.into_iter().any(|k| rack.can_place(k, slot));
    let c = cell.center();
    p.text(
        pos2(cell.left(), cell.top() - 12.0),
        Align2::LEFT_CENTER,
        format!("{:02}", slot + 1),
        FontId::monospace(10.0),
        GREY,
    );
    let response = live.then(|| {
        let sense = if addable {
            Sense::click()
        } else {
            Sense::hover()
        };
        ui.interact(cell, id, sense)
    });
    let popup = id.with("menu");
    if response.as_ref().is_some_and(Response::clicked) {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = live && ui.memory(|m| m.is_popup_open(popup));
    let colour = if !addable {
        OFF
    } else if open || response.as_ref().is_some_and(Response::hovered) {
        ACCENT
    } else {
        WHITE
    };
    p.extend(egui::Shape::dashed_line(
        &[
            cell.left_top(),
            cell.right_top(),
            cell.right_bottom(),
            cell.left_bottom(),
            cell.left_top(),
        ],
        Stroke::new(1.0_f32, if open { ACCENT } else { DIM }),
        5.0,
        4.0,
    ));
    let u = 9.0;
    p.line_segment(
        [c - vec2(u, 0.0), c + vec2(u, 0.0)],
        Stroke::new(1.2_f32, colour),
    );
    p.line_segment(
        [c - vec2(0.0, u), c + vec2(0.0, u)],
        Stroke::new(1.2_f32, colour),
    );

    let hint = if addable {
        "Add a module"
    } else {
        "Nothing can go here: each module once, pedals before the amp, the cabinet after it"
    };
    let response = response?.on_hover_text(hint);
    let mut chosen = None;
    egui::popup_below_widget(
        ui,
        popup,
        &response,
        PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(180.0);
            ui.label(egui::RichText::new("ADD MODULE").small().color(GREY));
            for kind in ModuleKind::ALL {
                let enabled = rack.can_place(kind, slot);
                let note = match rack.position(kind) {
                    Some(at) => format!("  ·  in slot {:02}", at + 1),
                    None if enabled => String::new(),
                    None => "  ·  not here".to_owned(),
                };
                let text = format!("{}{note}", kind.display_name());
                if ui
                    .add_enabled(enabled, egui::Button::new(text).frame(false))
                    .clicked()
                {
                    chosen = Some(kind);
                }
            }
        },
    );
    let kind = chosen?;
    let mut rack = *rack;
    rack.place(kind, slot).then_some(rack)
}

/// A level meter: a flat rectangle filling left to right in the accent colour, in the alert
/// colour at full scale, with the level in dB on it. `level_db` is a peak in dBFS.
pub fn meter(ui: &mut Ui, level_db: f32, size: Vec2) -> Response {
    use amp_ui::theme::meter::{CLIP_DB, FLOOR_DB, fill};
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, FAINT);
    let level = Rect::from_min_size(rect.min, vec2(rect.width() * fill(level_db), rect.height()));
    let ink = if level_db >= CLIP_DB {
        theme::ALERT
    } else {
        ACCENT
    };
    p.rect_filled(level, CornerRadius::ZERO, ink);
    p.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(amp_ui::theme::line::FINE, DIM),
        StrokeKind::Inside,
    );
    let text = if level_db <= FLOOR_DB + 1.0 {
        "—".to_string()
    } else if level_db >= CLIP_DB {
        "CLIP".to_string()
    } else {
        format!("{level_db:.0} dB")
    };
    let text_ink = if fill(level_db) > 0.5 { BLACK } else { WHITE };
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional((rect.height() * 0.7).min(12.0)),
        text_ink,
    );
    response
}
