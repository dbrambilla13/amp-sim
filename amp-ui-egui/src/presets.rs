//! Presets in the window: the quick strip in the bottom bar (previous and next preset, a menu
//! of the bank, the eight scenes) and, in the settings dialog, the manager. The same in the app
//! and the plugin; the sound goes through [`Host`], the files through
//! [`amp_ui::preset::Bank`].

use std::path::PathBuf;
use std::time::{Duration, Instant};

use amp_ui::Host;
use amp_ui::preset::{BANKS, Bank, Preset, SCENES, SLOTS, bank_name};
use egui::{Context, RichText, Ui, vec2};

use crate::theme::{ACCENT, BLACK, DIM, GREY, WHITE};

const NOTE_TIME: Duration = Duration::from_secs(4);

/// What the presets remember between frames.
pub struct PresetBar {
    dir: PathBuf,
    bank: usize,
    slots: Bank,
    /// The preset in use and its scene.
    slot: usize,
    scene: usize,
    /// The manager's name field.
    name: String,
    note: Option<(String, Instant)>,
}

impl PresetBar {
    pub fn new(dir: PathBuf) -> Self {
        let mut bar = Self {
            slots: Bank::load(&dir, 0),
            dir,
            bank: 0,
            slot: 0,
            scene: 0,
            name: String::new(),
            note: None,
        };
        bar.pick(0);
        bar
    }

    fn open_bank(&mut self, bank: usize) {
        self.bank = bank % BANKS;
        self.slots = Bank::load(&self.dir, self.bank);
        self.pick(self.slot);
    }

    fn pick(&mut self, slot: usize) {
        self.slot = slot;
        self.name = self.preset().map_or_else(String::new, |p| p.name.clone());
    }

    fn preset(&self) -> Option<&Preset> {
        self.slots.slots[self.slot].as_ref()
    }

    fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), Instant::now()));
    }

    /// Choose a slot and, if it holds a preset, load it.
    fn load(&mut self, slot: usize, host: &mut dyn Host) {
        self.pick(slot);
        self.scene = 0;
        if let Some(p) = self.preset().cloned() {
            p.apply(host);
            self.say(format!("Loaded {}", p.name));
        }
    }

    /// The next (`1`) or previous (`-1`) preset that exists, across the banks.
    fn step(&mut self, direction: isize, host: &mut dyn Host) {
        let total = (BANKS * SLOTS) as isize;
        let mut at = (self.bank * SLOTS + self.slot) as isize;
        for _ in 0..total {
            at = (at + direction).rem_euclid(total);
            let (bank, slot) = (at as usize / SLOTS, at as usize % SLOTS);
            if bank != self.bank {
                self.open_bank(bank);
            }
            if self.slots.slots[slot].is_some() {
                self.load(slot, host);
                return;
            }
        }
    }

    /// Choose scene `scene` and, if it holds a sound, recall it. An empty one is only chosen:
    /// it is where Save scene writes.
    fn recall_scene(&mut self, scene: usize, host: &mut dyn Host) {
        let Some(p) = self.preset().cloned() else {
            return;
        };
        self.scene = scene;
        if p.has_scene(scene) {
            p.apply_scene(scene, host);
        }
    }

    fn commit(&mut self, slot: usize, preset: Option<Preset>, said: String) {
        match Bank::set_slot(&self.dir, self.bank, slot, preset) {
            Ok(bank) => {
                self.slots = bank;
                self.pick(slot);
                self.say(said);
            }
            Err(e) => self.say(format!("Could not save: {e}")),
        }
    }

    fn banks(&mut self, ui: &mut Ui) {
        for b in 0..BANKS {
            let color = if b == self.bank { ACCENT } else { WHITE };
            if ui
                .button(RichText::new(bank_name(b)).color(color))
                .clicked()
            {
                self.open_bank(b);
            }
        }
    }

    fn scene_pads(&mut self, ui: &mut Ui, host: &mut dyn Host, width: f32) {
        for n in 0..SCENES {
            let has = self.preset().is_some_and(|p| p.has_scene(n));
            let color = if n == self.scene && self.preset().is_some() {
                ACCENT
            } else if has {
                WHITE
            } else {
                DIM
            };
            let pad = egui::Button::new(RichText::new((n + 1).to_string()).color(color))
                .min_size(vec2(width, 0.0));
            let r = ui.add(pad);
            let r = if has {
                r
            } else {
                r.on_hover_text("Empty: choose it, then Save scene in Settings > Presets")
            };
            if r.clicked() {
                self.recall_scene(n, host);
            }
        }
    }

    /// The strip in the bottom bar, in `ui`'s current layout.
    pub fn quick(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        if ui.small_button("<").clicked() {
            self.step(-1, host);
        }
        let shown = format!(
            "{}{}  {}",
            bank_name(self.bank),
            self.slot + 1,
            self.preset().map_or("empty", |p| p.name.as_str())
        );
        egui::ComboBox::from_id_salt("preset")
            .width(170.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.horizontal(|ui| self.banks(ui));
                for slot in 0..SLOTS {
                    let name = self.slots.slots[slot]
                        .as_ref()
                        .map_or("empty", |p| p.name.as_str());
                    let label = format!("{}{}  {}", bank_name(self.bank), slot + 1, name);
                    if ui.selectable_label(slot == self.slot, label).clicked() {
                        self.load(slot, host);
                    }
                }
            });
        if ui.small_button(">").clicked() {
            self.step(1, host);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("SCENE").small().color(GREY));
        self.scene_pads(ui, host, 18.0);
        self.show_note(ui);
    }

    fn show_note(&mut self, ui: &mut Ui) {
        if let Some((text, at)) = &self.note {
            if at.elapsed() < NOTE_TIME {
                ui.label(RichText::new(text).small().color(ACCENT));
            } else {
                self.note = None;
            }
        }
    }

    /// The manager, for the settings dialog.
    pub fn manage(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("BANK").small().color(GREY));
            self.banks(ui);
        });
        ui.add_space(8.0);
        let card = vec2((ui.available_width() - 30.0) / 4.0, 56.0);
        egui::Grid::new("preset-cards")
            .spacing([10.0, 10.0])
            .show(ui, |ui| {
                for slot in 0..SLOTS {
                    let (name, color) = match &self.slots.slots[slot] {
                        Some(p) if slot == self.slot => (p.name.clone(), ACCENT),
                        Some(p) => (p.name.clone(), WHITE),
                        None => ("Empty".to_string(), DIM),
                    };
                    let text = format!("{}{}\n{}", bank_name(self.bank), slot + 1, name);
                    let r = ui.add_sized(card, egui::Button::new(RichText::new(text).color(color)));
                    if r.clicked() {
                        self.load(slot, host);
                    }
                    if slot % 4 == 3 {
                        ui.end_row();
                    }
                }
            });
        ui.add_space(12.0);
        ui.separator();
        let slot_label = format!("{}{}", bank_name(self.bank), self.slot + 1);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&slot_label).small().color(GREY));
            ui.add(
                egui::TextEdit::singleline(&mut self.name)
                    .desired_width(220.0)
                    .char_limit(24)
                    .hint_text("name"),
            );
            let filled = self.preset().is_some();
            let label = if filled {
                "Replace with current sound"
            } else {
                "Save current sound here"
            };
            if ui
                .button(RichText::new(label).color(ACCENT))
                .on_hover_text(
                    "Saves the chain and the sound as scene 1; the other scenes are emptied",
                )
                .clicked()
            {
                let name = match self.name.trim() {
                    "" => slot_label.clone(),
                    n => n.to_string(),
                };
                let preset = Preset::capture(host, &name);
                self.scene = 0;
                self.commit(self.slot, Some(preset), format!("Saved in {slot_label}"));
            }
            if filled && ui.button("Clear").clicked() {
                self.commit(self.slot, None, format!("Cleared {slot_label}"));
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("SCENES").small().color(GREY));
            self.scene_pads(ui, host, 34.0);
            let n = self.scene;
            if let Some(mut p) = self.preset().cloned() {
                if ui
                    .button(RichText::new(format!("Save scene {}", n + 1)).color(ACCENT))
                    .on_hover_text("Keeps the knobs and lights now in this scene; the chain stays")
                    .clicked()
                {
                    p.store_scene(n, host);
                    self.commit(self.slot, Some(p.clone()), format!("Saved scene {}", n + 1));
                }
                if n > 0 && p.has_scene(n) && ui.button("Clear scene").clicked() {
                    p.clear_scene(n);
                    self.commit(self.slot, Some(p), format!("Cleared scene {}", n + 1));
                }
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "A scene keeps the knobs and the lights; the chain and the cabinet stay.",
            )
            .small()
            .color(GREY),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Files: {}", self.dir.display()))
                    .small()
                    .color(GREY),
            );
        });
        self.show_note(ui);
    }
}

/// The settings dialog's tabs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Audio,
    Presets,
}

/// The settings dialog: a modal with the Audio and Presets tabs. `content` draws the tab.
#[derive(Default)]
pub struct Dialog {
    pub open: bool,
    tab: Option<Tab>,
}

impl Dialog {
    pub fn show(&mut self, ctx: &Context, content: impl FnOnce(&mut Ui, Tab)) {
        if !self.open {
            return;
        }
        let frame = egui::Frame::popup(&ctx.global_style())
            .fill(BLACK)
            .stroke(egui::Stroke::new(1.5, WHITE))
            .inner_margin(16.0);
        let response = egui::Modal::new(egui::Id::NULL.with("settings"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(880.0);
                let tab = self.tab.get_or_insert(Tab::Audio);
                ui.horizontal(|ui| {
                    for (t, label) in [(Tab::Audio, "Audio"), (Tab::Presets, "Presets")] {
                        let color = if *tab == t { ACCENT } else { GREY };
                        let tab_button =
                            egui::Button::new(RichText::new(label).color(color)).frame(false);
                        if ui.add(tab_button).clicked() {
                            *tab = t;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.open = false;
                        }
                    });
                });
                ui.separator();
                ui.add_space(6.0);
                content(ui, *tab);
            });
        if response.should_close() {
            self.open = false;
        }
    }
}
