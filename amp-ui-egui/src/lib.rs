//! Draws [`amp_ui`]'s rack with egui: white lines on black, one cell per slot, signal flowing left
//! to right. Everything it shows comes from `amp-ui`; everything it changes goes through a
//! [`Host`].

use amp_core::Archetype;
use amp_ui::face::{self, Ink, Shape, TextSize};
use amp_ui::{Binding, Control, ControlKind, Face, Host, ModuleKind, SLOTS, faces};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, PopupCloseBehavior, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

/// Colours: the one accent is for lights, values being changed and selection.
pub mod theme {
    use egui::{Color32, Stroke, Visuals};

    pub const BLACK: Color32 = Color32::BLACK;
    pub const WHITE: Color32 = Color32::WHITE;
    /// Secondary lines and text, about 7:1 on black.
    pub const GREY: Color32 = Color32::from_rgb(0x9a, 0x9a, 0x9a);
    /// Cell borders and separators.
    pub const DIM: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
    /// Disabled controls.
    pub const OFF: Color32 = Color32::from_rgb(0x5a, 0x5a, 0x5a);
    pub const ACCENT: Color32 = Color32::from_rgb(0xe8, 0xb0, 0x4a);

    /// egui's own widgets (sliders, menus, buttons) in the same look.
    pub fn apply(ctx: &egui::Context) {
        let mut v = Visuals::dark();
        v.panel_fill = BLACK;
        v.window_fill = BLACK;
        v.extreme_bg_color = BLACK;
        v.window_stroke = Stroke::new(1.0_f32, WHITE);
        v.override_text_color = Some(WHITE);
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0_f32, BLACK);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.bg_fill = BLACK;
            w.weak_bg_fill = BLACK;
        }
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_gray(0x55));
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WHITE);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, DIM);
        ctx.set_visuals(v);
    }
}

use theme::{ACCENT, DIM, GREY, OFF, WHITE};

/// A cell: the slot's bar above the face.
const CELL_W: f32 = face::FACE_W;
const BAR_H: f32 = 36.0;
const CELL_H: f32 = BAR_H + face::FACE_H;
/// The wire between two cells, and the jacks at either end.
const WIRE_W: f32 = 16.0;
const JACK_W: f32 = 30.0;
/// Knob turn: -135° to +135° from the top.
const SWEEP: f32 = 270.0;
/// Pixels of vertical drag for the whole range; Shift is four times finer.
const DRAG_RANGE: f32 = 160.0;

/// The rack's size at scale 1.
pub fn natural_size() -> Vec2 {
    let n = SLOTS as f32;
    vec2(2.0 * JACK_W + (n + 1.0) * WIRE_W + n * CELL_W, CELL_H)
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
            Ink::Primary => Stroke::new(self.s(1.5), WHITE),
            Ink::Secondary => Stroke::new(self.s(1.0), GREY),
        }
    }
    fn font(&self, size: f32) -> FontId {
        FontId::proportional(self.s(size))
    }
}

/// Draw the rack in the space `ui` has left, scaled to fit, and apply what the musician does.
pub fn rack(ui: &mut Ui, host: &mut dyn Host) {
    let natural = natural_size();
    let room = ui.available_size();
    let scale = (room.x / natural.x).min(room.y / natural.y).clamp(0.5, 2.0);
    let size = natural * scale;
    let (outer, _) = ui.allocate_exact_size(room.max(size), Sense::hover());
    let top_left = outer.center() - size / 2.0;
    let xf = |x: f32| Xf {
        origin: top_left + vec2(x * scale, 0.0),
        scale,
    };

    let mut x = 0.0;
    jack(ui, xf(x), "IN");
    x += JACK_W;
    for slot in 0..SLOTS {
        wire(ui, xf(x));
        x += WIRE_W;
        match host.rack().get(slot) {
            Some(kind) => module(ui, host, xf(x), slot, kind),
            None => empty(ui, host, xf(x), slot),
        }
        x += CELL_W;
    }
    wire(ui, xf(x));
    x += WIRE_W;
    jack(ui, xf(x), "OUT");
}

fn jack(ui: &Ui, xf: Xf, label: &str) {
    let c = xf.p(face::pt(JACK_W / 2.0, CELL_H / 2.0));
    let p = ui.painter();
    p.circle_stroke(c, xf.s(11.0), Stroke::new(xf.s(1.5), WHITE));
    p.circle_filled(c, xf.s(4.0), WHITE);
    p.text(
        c + vec2(0.0, xf.s(24.0)),
        Align2::CENTER_CENTER,
        label,
        xf.font(10.0),
        GREY,
    );
}

fn wire(ui: &Ui, xf: Xf) {
    let y = CELL_H / 2.0;
    let stroke = Stroke::new(xf.s(1.2), GREY);
    let p = ui.painter();
    p.line_segment([xf.p(face::pt(0.0, y)), xf.p(face::pt(WIRE_W, y))], stroke);
    let tip = xf.p(face::pt(WIRE_W - 1.0, y));
    p.line_segment([tip, tip + vec2(-xf.s(5.0), -xf.s(4.0))], stroke);
    p.line_segment([tip, tip + vec2(-xf.s(5.0), xf.s(4.0))], stroke);
}

/// A small square button with a drawn icon. Returns whether it was clicked.
fn icon_button(ui: &mut Ui, rect: Rect, id: Id, icon: Icon, enabled: bool, hint: &str) -> bool {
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
    let p = ui.painter();
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(
            1.0_f32,
            if enabled {
                Color32::from_gray(0x55)
            } else {
                DIM
            },
        ),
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

#[derive(Clone, Copy)]
enum Icon {
    Left,
    Right,
    Remove,
}

fn module(ui: &mut Ui, host: &mut dyn Host, xf: Xf, slot: usize, kind: ModuleKind) {
    let cell = Rect::from_min_size(xf.origin, vec2(CELL_W, CELL_H) * xf.scale);
    ui.painter().rect_stroke(
        cell,
        CornerRadius::ZERO,
        Stroke::new(1.0_f32, DIM),
        StrokeKind::Inside,
    );

    // The slot's bar: number, family, move and remove.
    let bar_y = cell.top() + xf.s(BAR_H / 2.0);
    let p = ui.painter();
    p.text(
        pos2(cell.left() + xf.s(10.0), bar_y),
        Align2::LEFT_CENTER,
        format!("{:02}", slot + 1),
        FontId::monospace(xf.s(11.0)),
        GREY,
    );
    p.text(
        pos2(cell.left() + xf.s(34.0), bar_y),
        Align2::LEFT_CENTER,
        kind.family().to_uppercase(),
        xf.font(11.0),
        GREY,
    );
    p.line_segment(
        [
            pos2(cell.left(), cell.top() + xf.s(BAR_H)),
            pos2(cell.right(), cell.top() + xf.s(BAR_H)),
        ],
        Stroke::new(1.0_f32, Color32::from_gray(0x33)),
    );
    let button = |i: f32| {
        Rect::from_center_size(
            pos2(cell.right() - xf.s(22.0 + 32.0 * i), bar_y),
            Vec2::splat(xf.s(26.0)),
        )
    };
    let id = ui.id().with(("slot", slot));
    let mut rack = host.rack();
    let mut changed = false;
    if icon_button(
        ui,
        button(2.0),
        id.with("left"),
        Icon::Left,
        rack.can_move(slot, -1),
        "Move left",
    ) {
        changed |= rack.move_by(slot, -1);
    }
    if icon_button(
        ui,
        button(1.0),
        id.with("right"),
        Icon::Right,
        rack.can_move(slot, 1),
        "Move right",
    ) {
        changed |= rack.move_by(slot, 1);
    }
    let removable = kind.removable();
    let hint = if removable {
        "Remove"
    } else {
        "The amp stays in the rack"
    };
    if icon_button(
        ui,
        button(0.0),
        id.with("remove"),
        Icon::Remove,
        removable,
        hint,
    ) {
        changed |= rack.remove(slot);
    }
    if changed {
        host.set_rack(rack);
        return;
    }

    let face_xf = Xf {
        origin: xf.origin + vec2(0.0, xf.s(BAR_H)),
        scale: xf.scale,
    };
    let face = faces::face(kind, host.archetype());
    draw_face(ui, host, face_xf, &face, id);
}

fn draw_face(ui: &mut Ui, host: &mut dyn Host, xf: Xf, face: &Face, id: Id) {
    let p = ui.painter().clone();
    for shape in face.drawing {
        match *shape {
            Shape::Line(a, b, ink) => {
                p.line_segment([xf.p(a), xf.p(b)], xf.stroke(ink));
            }
            Shape::Rect { rect, radius, ink } => {
                p.rect_stroke(
                    xf.r(rect),
                    CornerRadius::same(xf.s(radius).round() as u8),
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
            Shape::Text {
                at,
                text,
                size,
                ink,
            } => {
                let (px, colour) = match (size, ink) {
                    (TextSize::Title, Ink::Primary) => (15.0, WHITE),
                    (TextSize::Title, Ink::Secondary) => (15.0, GREY),
                    (TextSize::Small, Ink::Primary) => (10.0, WHITE),
                    (TextSize::Small, Ink::Secondary) => (10.0, GREY),
                };
                p.text(xf.p(at), Align2::CENTER_CENTER, text, xf.font(px), colour);
            }
        }
    }
    for (i, control) in face.controls.iter().enumerate() {
        let id = id.with(("control", i));
        match control.kind {
            ControlKind::Knob => knob(ui, host, xf, control, id),
            ControlKind::Toggle => toggle(ui, host, xf, control, id),
            ControlKind::Footswitch => footswitch(ui, host, xf, control, id),
            ControlKind::Led => led(ui, host, xf, control),
            ControlKind::ModelSelect => model_select(ui, host, xf, control, id),
            ControlKind::IrSelect => ir_select(ui, host, xf, control, id),
            ControlKind::OpenFolder => {
                if text_button(ui, xf, control, id) {
                    host.open_ir_folder();
                }
            }
            ControlKind::Rescan => {
                if text_button(ui, xf, control, id) {
                    host.rescan_irs();
                }
            }
            ControlKind::IrStatus => {
                let rect = xf.r(control.rect);
                ui.painter().with_clip_rect(rect).text(
                    rect.left_center(),
                    Align2::LEFT_CENTER,
                    host.ir_status(),
                    xf.font(10.0),
                    GREY,
                );
            }
        }
    }
}

/// The control's label under it, or `value` in the accent while it changes. Smaller controls get
/// smaller lettering, so neighbours' labels do not meet.
fn caption(ui: &Ui, xf: Xf, rect: Rect, label: &str, value: Option<f32>) {
    let size = (rect.width() / xf.scale * 0.3).clamp(9.5, 11.0);
    let at = pos2(rect.center().x, rect.bottom() + xf.s(size));
    let p = ui.painter();
    match value {
        Some(v) => p.text(
            at,
            Align2::CENTER_CENTER,
            format!("{:.1}", v * 10.0),
            FontId::monospace(xf.s(size)),
            ACCENT,
        ),
        None => p.text(
            at,
            Align2::CENTER_CENTER,
            label.to_uppercase(),
            xf.font(size),
            WHITE,
        ),
    };
}

fn gesture(host: &mut dyn Host, binding: Binding, value: f32) {
    host.begin(binding);
    host.set(binding, value);
    host.end(binding);
}

fn knob(ui: &mut Ui, host: &mut dyn Host, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = ui.interact(rect.expand(xf.s(6.0)), id, Sense::click_and_drag());
    let mut shown = control.shown(host.value(binding));
    if response.drag_started() {
        host.begin(binding);
    }
    if response.dragged() {
        let range = if ui.input(|i| i.modifiers.shift) {
            DRAG_RANGE * 4.0
        } else {
            DRAG_RANGE
        };
        shown = (shown - response.drag_delta().y / xf.s(range)).clamp(0.0, 1.0);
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

    let p = ui.painter();
    let c = rect.center();
    let r = rect.width() / 2.0;
    let angle = |v: f32| (-90.0 - SWEEP / 2.0 + v * SWEEP).to_radians();
    let at = |a: f32, d: f32| c + vec2(a.cos(), a.sin()) * d;
    for i in 0..=10 {
        let a = angle(i as f32 / 10.0);
        let long = if i % 5 == 0 { 6.0 } else { 4.0 };
        p.line_segment(
            [at(a, r + xf.s(2.0)), at(a, r + xf.s(long))],
            Stroke::new(xf.s(1.2), GREY),
        );
    }
    let ring = if response.hovered() || response.dragged() {
        ACCENT
    } else {
        WHITE
    };
    p.circle_stroke(c, r, Stroke::new(xf.s(1.5), ring));
    p.circle_stroke(c, (r - xf.s(8.0)).max(1.0), Stroke::new(xf.s(1.0), GREY));
    p.line_segment(
        [c, at(angle(shown), r - xf.s(5.0))],
        Stroke::new(xf.s(2.0), WHITE),
    );
    let busy = response.dragged() || response.hovered();
    caption(ui, xf, rect, control.label, busy.then_some(shown));
    response.on_hover_text("Drag up or down (Shift: finer). Double-click: back to default.");
}

fn toggle(ui: &mut Ui, host: &mut dyn Host, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = ui.interact(rect, id, Sense::click());
    let on = host.value(binding) > 0.5;
    if response.clicked() {
        gesture(host, binding, if on { 0.0 } else { 1.0 });
    }
    let on = host.value(binding) > 0.5;
    let p = ui.painter();
    let body = rect.shrink2(vec2(xf.s(4.0), xf.s(2.0)));
    let edge = if response.hovered() { ACCENT } else { WHITE };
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
    caption(ui, xf, rect, control.label, None);
}

fn footswitch(ui: &mut Ui, host: &mut dyn Host, xf: Xf, control: &Control, id: Id) {
    let Some(binding) = control.binding else {
        return;
    };
    let rect = xf.r(control.rect);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        let on = host.value(binding) > 0.5;
        gesture(host, binding, if on { 0.0 } else { 1.0 });
    }
    let p = ui.painter();
    let c = rect.center();
    let edge = if response.hovered() { ACCENT } else { WHITE };
    p.circle_stroke(c, rect.width() / 2.0, Stroke::new(xf.s(1.5), edge));
    p.circle_stroke(c, rect.width() / 3.4, Stroke::new(xf.s(1.5), WHITE));
}

fn led(ui: &Ui, host: &dyn Host, xf: Xf, control: &Control) {
    let rect = xf.r(control.rect);
    let lit = control.binding.is_none_or(|b| host.value(b) > 0.5);
    let p = ui.painter();
    let r = rect.width() / 2.0;
    if lit {
        p.circle_filled(rect.center(), r, ACCENT);
    } else {
        p.circle_stroke(rect.center(), r, Stroke::new(xf.s(1.2), GREY));
    }
}

/// An outlined button with the control's label. Returns whether it was clicked.
fn text_button(ui: &mut Ui, xf: Xf, control: &Control, id: Id) -> bool {
    let rect = xf.r(control.rect);
    let response = ui.interact(rect, id, Sense::click());
    let edge = if response.hovered() {
        WHITE
    } else {
        Color32::from_gray(0x55)
    };
    let p = ui.painter();
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        control.label.to_uppercase(),
        xf.font(10.0),
        WHITE,
    );
    response.clicked()
}

/// A field that opens a menu below it.
fn menu_field(
    ui: &mut Ui,
    xf: Xf,
    rect: Rect,
    id: Id,
    draw: impl FnOnce(&egui::Painter, Rect),
    menu: impl FnOnce(&mut Ui),
) {
    let response: Response = ui.interact(rect, id, Sense::click());
    let popup = id.with("menu");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = ui.memory(|m| m.is_popup_open(popup));
    let edge = if open || response.hovered() {
        ACCENT
    } else {
        WHITE
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), theme::BLACK);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(xf.s(1.5), edge),
        StrokeKind::Inside,
    );
    draw(p, rect);
    // The chevron.
    let c = pos2(rect.right() - xf.s(14.0), rect.center().y);
    let u = xf.s(4.0);
    let stroke = Stroke::new(xf.s(1.5), WHITE);
    p.line_segment([c + vec2(-u, -u / 2.0), c + vec2(0.0, u / 2.0)], stroke);
    p.line_segment([c + vec2(0.0, u / 2.0), c + vec2(u, -u / 2.0)], stroke);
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

fn model_select(ui: &mut Ui, host: &mut dyn Host, xf: Xf, control: &Control, id: Id) {
    let rect = xf.r(control.rect);
    let current = host.archetype();
    let mut chosen = None;
    menu_field(
        ui,
        xf,
        rect,
        id,
        |p, rect| {
            let x = rect.left() + xf.s(10.0);
            p.text(
                pos2(x, rect.center().y - xf.s(7.0)),
                Align2::LEFT_CENTER,
                current.display_name().to_uppercase(),
                xf.font(12.5),
                WHITE,
            );
            p.text(
                pos2(x, rect.center().y + xf.s(10.0)),
                Align2::LEFT_CENTER,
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

fn ir_select(ui: &mut Ui, host: &mut dyn Host, xf: Xf, control: &Control, id: Id) {
    let rect = xf.r(control.rect);
    ui.painter().text(
        pos2(rect.left(), rect.top() - xf.s(8.0)),
        Align2::LEFT_CENTER,
        control.label.to_uppercase(),
        xf.font(10.0),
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
        xf,
        rect,
        id,
        |p, rect| {
            let text = rect.shrink2(vec2(xf.s(8.0), 0.0));
            let text = Rect::from_min_max(text.min, pos2(text.max.x - xf.s(20.0), text.max.y));
            p.with_clip_rect(text).text(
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

fn empty(ui: &mut Ui, host: &mut dyn Host, xf: Xf, slot: usize) {
    let cell = Rect::from_min_size(xf.origin, vec2(CELL_W, CELL_H) * xf.scale);
    let p = ui.painter();
    let corners = [
        cell.left_top(),
        cell.right_top(),
        cell.right_bottom(),
        cell.left_bottom(),
        cell.left_top(),
    ];
    p.extend(egui::Shape::dashed_line(
        &corners,
        Stroke::new(1.0_f32, DIM),
        xf.s(5.0),
        xf.s(4.0),
    ));
    let c = cell.center();
    p.text(
        c - vec2(0.0, xf.s(56.0)),
        Align2::CENTER_CENTER,
        format!("{:02}", slot + 1),
        FontId::monospace(xf.s(11.0)),
        GREY,
    );
    p.text(
        c + vec2(0.0, xf.s(52.0)),
        Align2::CENTER_CENTER,
        "EMPTY SLOT",
        xf.font(11.0),
        GREY,
    );

    let rack = host.rack();
    let addable = ModuleKind::ALL.into_iter().any(|k| rack.can_place(k, slot));
    let id = ui.id().with(("empty", slot));
    let plus = Rect::from_center_size(c, Vec2::splat(xf.s(64.0)));
    let response = ui.interact(
        plus,
        id,
        if addable {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let popup = id.with("menu");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = ui.memory(|m| m.is_popup_open(popup));
    let colour = if !addable {
        OFF
    } else if open || response.hovered() {
        ACCENT
    } else {
        WHITE
    };
    let p = ui.painter();
    p.extend(egui::Shape::dashed_line(
        &[
            plus.left_top(),
            plus.right_top(),
            plus.right_bottom(),
            plus.left_bottom(),
            plus.left_top(),
        ],
        Stroke::new(xf.s(1.5), colour),
        xf.s(4.0),
        xf.s(3.0),
    ));
    let u = xf.s(12.0);
    p.line_segment(
        [c - vec2(u, 0.0), c + vec2(u, 0.0)],
        Stroke::new(xf.s(1.2), colour),
    );
    p.line_segment(
        [c - vec2(0.0, u), c + vec2(0.0, u)],
        Stroke::new(xf.s(1.2), colour),
    );
    let hint = if addable {
        "Add a module"
    } else {
        "Nothing can go here: each module once, pedals before the amp, the cabinet after it"
    };
    let response = response.on_hover_text(hint);

    let mut chosen = None;
    egui::popup_below_widget(
        ui,
        popup,
        &response,
        PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(xf.s(180.0));
            ui.label(egui::RichText::new("ADD MODULE").small().color(GREY));
            for kind in ModuleKind::ALL {
                let note = match rack.position(kind) {
                    Some(at) => format!("in slot {:02}", at + 1),
                    None if rack.can_place(kind, slot) => String::new(),
                    None => "not here".to_owned(),
                };
                let enabled = rack.can_place(kind, slot);
                let text = if note.is_empty() {
                    kind.display_name().to_owned()
                } else {
                    format!("{}  ·  {note}", kind.display_name())
                };
                if ui
                    .add_enabled(enabled, egui::Button::new(text).frame(false))
                    .clicked()
                {
                    chosen = Some(kind);
                }
            }
        },
    );
    if let Some(kind) = chosen {
        let mut rack = rack;
        if rack.place(kind, slot) {
            host.set_rack(rack);
        }
    }
}
