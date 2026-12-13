//! The plugin with its real window, outside a host: to look at the interface.
//! `cargo run -p amp-plugin --features standalone --example window -- --backend dummy`

fn main() {
    nih_plug::wrapper::standalone::nih_export_standalone::<amp_plugin::AmpPlugin>();
}
