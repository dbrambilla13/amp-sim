//! The preset strip: the bank, its eight slots and Save. The same in the app and the plugin;
//! the sound goes through [`Host`], the files through [`amp_ui::preset::Bank`].

use std::path::PathBuf;
use std::time::{Duration, Instant};

use amp_ui::Host;
use amp_ui::preset::{BANKS, Bank, Preset, SLOTS, bank_name};
use egui::{RichText, Ui};

use crate::theme::{ACCENT, DIM, GREY, WHITE};

const NOTE_TIME: Duration = Duration::from_secs(4);

/// What the strip remembers between frames.
pub struct PresetBar {
    dir: PathBuf,
    bank: usize,
    slots: Bank,
    /// The slot Save writes to and the name field edits.
    slot: usize,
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
        self.name = self.slots.slots[slot]
            .as_ref()
            .map_or_else(String::new, |p| p.name.clone());
    }

    fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), Instant::now()));
    }

    /// Draws the strip in `ui`'s current layout.
    pub fn show(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        ui.label(RichText::new("PRESETS").small().color(GREY));
        if ui.small_button("<").clicked() {
            self.open_bank(self.bank + BANKS - 1);
        }
        ui.label(RichText::new(bank_name(self.bank)).color(WHITE));
        if ui.small_button(">").clicked() {
            self.open_bank(self.bank + 1);
        }
        for i in 0..SLOTS {
            let preset = &self.slots.slots[i];
            let color = if i == self.slot {
                ACCENT
            } else if preset.is_some() {
                WHITE
            } else {
                DIM
            };
            let mut button = ui.button(RichText::new((i + 1).to_string()).color(color));
            if let Some(p) = preset {
                button = button.on_hover_text(&p.name);
            }
            if button.clicked() {
                self.pick(i);
                if let Some(p) = self.slots.slots[i].clone() {
                    p.apply(host);
                    self.say(format!("Loaded {}", p.name));
                }
            }
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.name)
                .desired_width(110.0)
                .char_limit(24)
                .hint_text("name"),
        );
        if ui
            .button(RichText::new("SAVE").color(ACCENT))
            .on_hover_text("Save the sound in the chosen slot, replacing what is there")
            .clicked()
        {
            let name = match self.name.trim() {
                "" => format!("{}{}", bank_name(self.bank), self.slot + 1),
                n => n.to_string(),
            };
            let preset = Preset::capture(host, &name);
            self.name = name;
            match Bank::save_slot(&self.dir, self.bank, self.slot, preset) {
                Ok(bank) => {
                    self.slots = bank;
                    self.say(format!(
                        "Saved in {}{}",
                        bank_name(self.bank),
                        self.slot + 1
                    ));
                }
                Err(e) => self.say(format!("Could not save: {e}")),
            }
        }
        if let Some((text, at)) = &self.note {
            if at.elapsed() < NOTE_TIME {
                ui.label(RichText::new(text).small().color(ACCENT));
            } else {
                self.note = None;
            }
        }
    }
}
