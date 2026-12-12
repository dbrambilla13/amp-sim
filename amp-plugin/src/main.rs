//! Amp Sim as a standalone app: the plugin and its window, between the audio interface's input
//! and output.
//!
//! Started without arguments (a double-click on the Mac app) it opens the system's default
//! input and output at the input's sample rate, with a 128-sample buffer and the plugin layout
//! whose channel counts match the devices (nih-plug's audio backend opens a device only with
//! exactly the layout's channels, and otherwise falls back to a silent dummy backend). Any
//! argument hands over to nih-plug's own options instead: `amp-sim-app --help` lists them
//! (devices, sample rate, buffer size, layout).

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
        let mut found = [
            (String::from("none"), 0u32, 0u32),
            (String::from("none"), 0, 0),
        ];
        if let Some(input) = host.default_input_device() {
            if let Ok(name) = input.name() {
                args.extend(["--input-device".into(), name.clone()]);
                found[0].0 = name;
            }
            if let Ok(config) = input.default_input_config() {
                args.extend(["--sample-rate".into(), config.sample_rate().0.to_string()]);
                found[0].1 = config.channels() as u32;
                found[0].2 = config.sample_rate().0;
            }
        }
        if let Some(output) = host.default_output_device() {
            if let Ok(name) = output.name() {
                args.extend(["--output-device".into(), name.clone()]);
                found[1].0 = name;
            }
            if let Ok(config) = output.default_output_config() {
                found[1].1 = config.channels() as u32;
                found[1].2 = config.sample_rate().0;
            }
        }
        // nih-plug's logger starts later: print straight to stderr.
        let [(in_name, ins, in_rate), (out_name, outs, out_rate)] = &found;
        eprintln!(
            "Amp Sim: input '{in_name}' ({ins} channels, {in_rate} Hz), \
             output '{out_name}' ({outs} channels, {out_rate} Hz)"
        );
        match layout_for((*ins, *outs)) {
            Some(layout) => args.extend(["--audio-layout".into(), layout.to_string()]),
            None => eprintln!(
                "Amp Sim works with 1 or 2 inputs and 1 or 2 outputs (not 2 inputs and 1 \
                 output); this interface has {ins} inputs and {outs} outputs. Pick a layout \
                 with --audio-layout (an empty value lists them)."
            ),
        }
        args.extend(["--period-size".into(), PERIOD.into()]);
    }
    nih_export_standalone_with_args::<AmpPlugin, _>(args);
}

/// The 1-based index of the plugin layout with these (input, output) channel counts.
fn layout_for((inputs, outputs): (u32, u32)) -> Option<usize> {
    AmpPlugin::AUDIO_IO_LAYOUTS
        .iter()
        .position(|layout| {
            layout.main_input_channels.map(|c| c.get()) == Some(inputs)
                && layout.main_output_channels.map(|c| c.get()) == Some(outputs)
        })
        .map(|index| index + 1)
}

#[cfg(test)]
mod tests {
    use super::layout_for;

    #[test]
    fn picks_the_layout_matching_the_interface() {
        assert_eq!(layout_for((1, 1)), Some(1));
        assert_eq!(layout_for((2, 2)), Some(2));
        assert_eq!(layout_for((1, 2)), Some(3));
        assert_eq!(layout_for((4, 4)), None);
    }
}
