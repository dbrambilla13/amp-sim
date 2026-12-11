//! Render a WAV file through the amplifier.
//!
//! The input is mixed to mono; the output is a mono 32-bit float WAV at the input's rate.

use std::path::PathBuf;

use amp_core::{Amp, Archetype, Controls};
use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};

const BLOCK: usize = 512;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Input WAV (dry guitar, ideally a DI recording).
    input: PathBuf,
    /// Output WAV.
    output: PathBuf,
    #[arg(long, value_enum, default_value_t = Style::Clean)]
    archetype: Style,
    /// Knobs go from 0 to 10, as on the amp.
    #[arg(long, default_value_t = 5.0)]
    gain: f32,
    #[arg(long, default_value_t = 5.0)]
    bass: f32,
    #[arg(long, default_value_t = 5.0)]
    mid: f32,
    #[arg(long, default_value_t = 5.0)]
    treble: f32,
    #[arg(long, default_value_t = 5.0)]
    presence: f32,
    #[arg(long, default_value_t = 5.0)]
    master: f32,
    /// Output level in dB.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    output_db: f32,
    /// Load the power amp with a resistor instead of a simulated loudspeaker.
    #[arg(long)]
    no_speaker_load: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Style {
    /// British Chime (reference: AC30 Top Boost).
    Chime,
    /// American Clean (reference: Twin Reverb).
    Clean,
    /// British Crunch (reference: Plexi).
    Crunch,
}

impl From<Style> for Archetype {
    fn from(style: Style) -> Self {
        match style {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let (samples, sample_rate) = read_mono(&args.input)?;

    let mut amp = Amp::new(sample_rate as f32);
    amp.set_controls(Controls {
        archetype: args.archetype.into(),
        gain: args.gain / 10.0,
        bass: args.bass / 10.0,
        mid: args.mid / 10.0,
        treble: args.treble / 10.0,
        presence: args.presence / 10.0,
        master: args.master / 10.0,
        output_db: args.output_db,
        speaker_load: !args.no_speaker_load,
    });
    amp.reset();

    let mut out = samples;
    for block in out.chunks_mut(BLOCK) {
        amp.process(block);
    }

    write_mono(&args.output, &out, sample_rate)?;
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    eprintln!(
        "{} → {} ({} samples, {} Hz, peak {:.1} dBFS)",
        args.input.display(),
        args.output.display(),
        out.len(),
        sample_rate,
        20.0 * peak.max(1e-9).log10()
    );
    Ok(())
}

fn read_mono(path: &PathBuf) -> Result<(Vec<f32>, u32)> {
    let mut reader =
        hound::WavReader::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let spec = reader.spec();
    let channels = spec.channels as usize;
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            if spec.bits_per_sample == 0 || spec.bits_per_sample > 32 {
                bail!("unsupported bit depth {}", spec.bits_per_sample);
            }
            let scale = 1.0 / (1u64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 * scale))
                .collect::<Result<_, _>>()?
        }
    };
    let mono = interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    Ok((mono, spec.sample_rate))
}

fn write_mono(path: &PathBuf, samples: &[f32], sample_rate: u32) -> Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .with_context(|| format!("cannot write {}", path.display()))?;
    for &s in samples {
        writer.write_sample(s)?;
    }
    writer.finalize()?;
    Ok(())
}
