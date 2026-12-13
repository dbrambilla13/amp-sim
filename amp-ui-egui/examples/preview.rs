//! The rack in a window of its own, with values held in memory: to work on the look without a
//! plugin host. `cargo run -p amp-ui-egui --example preview`
//!
//! `AMP_UI_RACK=<bits>` starts from another rack ([`Rack::to_bits`]) and `AMP_UI_STYLE=<0..5>`
//! from another archetype.

use std::collections::HashMap;

use amp_core::Archetype;
use amp_ui::{Binding, Host, Rack};
use eframe::egui;

struct Preview {
    values: HashMap<Binding, f32>,
    archetype: Archetype,
    rack: Rack,
    irs: Vec<String>,
    ir: String,
}

impl Host for Preview {
    fn value(&self, binding: Binding) -> f32 {
        self.values
            .get(&binding)
            .copied()
            .unwrap_or_else(|| self.default_value(binding))
    }
    fn default_value(&self, binding: Binding) -> f32 {
        match binding {
            Binding::PedalOn | Binding::CabOn => 1.0,
            Binding::Jumped => 0.0,
            _ => 0.5,
        }
    }
    fn begin(&mut self, _: Binding) {}
    fn set(&mut self, binding: Binding, value: f32) {
        self.values.insert(binding, value);
    }
    fn end(&mut self, _: Binding) {}
    fn archetype(&self) -> Archetype {
        self.archetype
    }
    fn set_archetype(&mut self, archetype: Archetype) {
        self.archetype = archetype;
    }
    fn rack(&self) -> Rack {
        self.rack
    }
    fn set_rack(&mut self, rack: Rack) {
        self.rack = rack;
    }
    fn irs(&self) -> &[String] {
        &self.irs
    }
    fn ir(&self) -> String {
        self.ir.clone()
    }
    fn select_ir(&mut self, name: &str) {
        self.ir = name.to_owned();
    }
    fn rescan_irs(&mut self) {}
    fn open_ir_folder(&self) {}
    fn ir_status(&self) -> String {
        format!("Loaded {}", self.ir)
    }
}

impl eframe::App for Preview {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(amp_ui_egui::theme::BLACK)
                    .inner_margin(16.0),
            )
            .show(ctx, |ui| amp_ui_egui::rack(ui, self));
    }
}

fn main() -> eframe::Result {
    let env = |name: &str| std::env::var(name).ok();
    let rack = env("AMP_UI_RACK")
        .and_then(|b| b.parse().ok())
        .map_or_else(Rack::default, Rack::from_bits);
    let archetype = env("AMP_UI_STYLE")
        .and_then(|s| s.parse::<usize>().ok())
        .and_then(|i| Archetype::ALL.get(i).copied())
        .unwrap_or(Archetype::BritishCrunch);
    let size = amp_ui_egui::natural_size() + egui::vec2(32.0, 32.0);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size),
        ..Default::default()
    };
    eframe::run_native(
        "Amp Sim rack",
        options,
        Box::new(move |cc| {
            amp_ui_egui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(Preview {
                values: HashMap::new(),
                archetype,
                rack,
                irs: vec!["4x12 greenback 57.wav".into(), "2x12 blue.wav".into()],
                ir: "4x12 greenback 57.wav".into(),
            }))
        }),
    )
}
