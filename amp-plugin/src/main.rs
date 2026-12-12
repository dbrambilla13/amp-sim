//! Amp Sim as a standalone app: the plugin and its window, between the audio interface's input
//! and output.
//!
//! Started without arguments (a double-click on the Mac app) it opens the system's default
//! input and output at the input's sample rate, with a 128-sample buffer. Any argument hands
//! over to nih-plug's own options instead: `amp-sim-app --help` lists them (devices, sample
//! rate, buffer size).

use amp_plugin::AmpPlugin;
use cpal::traits::{DeviceTrait, HostTrait};
use nih_plug::prelude::*;

const PERIOD: &str = "128";

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    // macOS may pass a process serial number (-psn_…) to an app opened from the Finder.
    let double_clicked = !args.iter().skip(1).any(|a| !a.starts_with("-psn_"));
    if double_clicked {
        args.truncate(1);
        let host = cpal::default_host();
        if let Some(input) = host.default_input_device() {
            if let Ok(name) = input.name() {
                args.extend(["--input-device".into(), name]);
            }
            if let Ok(config) = input.default_input_config() {
                args.extend(["--sample-rate".into(), config.sample_rate().0.to_string()]);
            }
        }
        if let Some(Ok(name)) = host.default_output_device().map(|d| d.name()) {
            args.extend(["--output-device".into(), name]);
        }
        args.extend(["--period-size".into(), PERIOD.into()]);
    }
    nih_export_standalone_with_args::<AmpPlugin, _>(args);
}
