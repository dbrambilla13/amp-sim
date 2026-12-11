//! `render`: a WAV file through the amplifier. The input is mixed to mono; the output is a mono
//! 32-bit float WAV at the input's rate. With `--ir` or `--cab` the result also goes through a
//! cabinet IR, for listening only.
//!
//! `synth`: a synthetic guitar DI (single coil or humbucker) for repeatable tests.

mod cab;
mod synth;

use std::path::{Path, PathBuf};

use amp_core::{Amp, Archetype, Controls, Factor};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};

const BLOCK: usize = 512;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Render a WAV through the amplifier.
    Render(Args),
    /// Write a synthetic guitar DI phrase (volts at the amp input: 1.0 = 1 V).
    Synth(SynthArgs),
}

#[derive(clap::Args)]
struct SynthArgs {
    /// Output WAV.
    output: PathBuf,
    #[arg(long, value_enum, default_value_t = PickupArg::Single)]
    pickup: PickupArg,
    /// Default: neck for the single coil, bridge for the humbucker.
    #[arg(long, value_enum)]
    position: Option<PositionArg>,
    #[arg(long, default_value_t = 48_000)]
    sample_rate: u32,
}

#[derive(Clone, Copy, ValueEnum)]
enum PickupArg {
    /// Strat-style single coil.
    Single,
    /// Les Paul-style humbucker.
    Humbucker,
}

#[derive(Clone, Copy, ValueEnum)]
enum PositionArg {
    Neck,
    Bridge,
}

#[derive(clap::Args)]
struct Args {
    /// Input WAV (dry guitar, ideally a DI recording). A sample of 1.0 is 1 V at the amp input.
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
    /// Oversampling of the nonlinear stages: 1, 2, 4 or 8.
    #[arg(long, default_value_t = 4, value_parser = parse_factor)]
    oversampling: usize,
    /// Convolve the result with this cabinet IR (WAV), for listening.
    #[arg(long, conflicts_with = "cab")]
    ir: Option<PathBuf>,
    /// Convolve with the archetype's own cabinet: irs/<chime|clean|crunch>.wav (see irs/README.md).
    #[arg(long)]
    cab: bool,
    /// Use the input from this many seconds.
    #[arg(long)]
    start: Option<f64>,
    /// Use the input up to this many seconds.
    #[arg(long)]
    end: Option<f64>,
    /// Gain applied to the input before the amp, in dB (to match a recording's level to a
    /// guitar's volts).
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    input_gain_db: f32,
    /// Scale the result to this RMS level in dBFS (for loudness-matched comparisons), keeping
    /// the peak at or below -1 dBFS.
    #[arg(long, allow_negative_numbers = true)]
    normalize: Option<f32>,
}

fn parse_factor(s: &str) -> Result<usize, String> {
    let ratio: usize = s.parse().map_err(|_| format!("not a number: {s}"))?;
    Factor::from_ratio(ratio)
        .map(|_| ratio)
        .ok_or_else(|| "must be 1, 2, 4 or 8".to_string())
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "lower")]
enum Style {
    /// British Chime (reference: AC30 Top Boost).
    Chime,
    /// American Clean (reference: Twin Reverb).
    Clean,
    /// British Crunch (reference: Plexi).
    Crunch,
}

impl Style {
    /// The cabinet IR for this archetype, as `irs/fetch.sh` names it.
    fn cab_ir(self) -> PathBuf {
        let name = match self {
            Style::Chime => "chime",
            Style::Clean => "clean",
            Style::Crunch => "crunch",
        };
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../irs")
            .join(format!("{name}.wav"))
    }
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
    match Cli::parse().command {
        Command::Render(args) => render(args),
        Command::Synth(args) => {
            let pickup = match args.pickup {
                PickupArg::Single => synth::Pickup::SingleCoil,
                PickupArg::Humbucker => synth::Pickup::Humbucker,
            };
            let position = match (args.position, args.pickup) {
                (Some(PositionArg::Neck), _) | (None, PickupArg::Single) => synth::Position::Neck,
                (Some(PositionArg::Bridge), _) | (None, PickupArg::Humbucker) => {
                    synth::Position::Bridge
                }
            };
            let out = synth::render(pickup, position, args.sample_rate);
            write_mono(&args.output, &out, args.sample_rate)?;
            eprintln!(
                "{} ({:.1} s, {:?} at the {:?})",
                args.output.display(),
                out.len() as f64 / args.sample_rate as f64,
                pickup,
                position
            );
            Ok(())
        }
    }
}

fn render(args: Args) -> Result<()> {
    let (samples, sample_rate) = read_mono(&args.input)?;
    let at = |secs: Option<f64>, default: usize| {
        secs.map_or(default, |s| {
            ((s.max(0.0) * sample_rate as f64) as usize).min(samples.len())
        })
    };
    let (from, to) = (at(args.start, 0), at(args.end, samples.len()));
    if from >= to {
        bail!("--start must be before --end and inside the file");
    }
    let input_gain = 10f32.powf(args.input_gain_db / 20.0);
    let samples: Vec<f32> = samples[from..to].iter().map(|v| v * input_gain).collect();

    let mut amp = Amp::new(sample_rate as f32);
    amp.set_oversampling(Factor::from_ratio(args.oversampling).expect("validated by clap"));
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

    let ir_path = args
        .ir
        .clone()
        .or_else(|| args.cab.then(|| args.archetype.cab_ir()));
    if let Some(path) = &ir_path {
        if !path.exists() {
            bail!(
                "IR not found: {} (run irs/fetch.sh to download the archetypes' cabinets)",
                path.display()
            );
        }
        let (ir, ir_rate) = read_mono(path)?;
        let ir = cab::prepare_ir(ir, ir_rate, sample_rate)?;
        out = cab::convolve(&out, &ir);
        eprintln!("cabinet: {} ({} samples)", path.display(), ir.len());
    }

    if let Some(target_db) = args.normalize {
        let rms = (out.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / out.len().max(1) as f64)
            .sqrt() as f32;
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        if rms > 0.0 {
            let gain = (10f32.powf(target_db / 20.0) / rms).min(10f32.powf(-1.0 / 20.0) / peak);
            out.iter_mut().for_each(|v| *v *= gain);
        }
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
    if peak > 1.0 {
        eprintln!(
            "peak above 0 dBFS: the float WAV keeps it, but lower --output-db before playback"
        );
    }
    Ok(())
}

fn read_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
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

fn write_mono(path: &Path, samples: &[f32], sample_rate: u32) -> Result<()> {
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
