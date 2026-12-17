//! The app's audio engine: one input stream and one output stream (CoreAudio on a Mac), joined
//! by a lock-free ring buffer.
//!
//! The input callback takes the guitar's channel out of however many the input device has and
//! pushes it into the ring. The output callback pulls it, runs the amp and the cabinet, and
//! writes the result on the chosen output channel pair; the other outputs get silence. Each
//! device is opened with its own channel count, so any interface works whatever its number of
//! inputs and outputs. Nothing in the callbacks allocates, locks (only `try_lock`) or blocks.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use amp_core::{
    Amp, Controls, Delay, DelayControls, FilterControls, NoiseGate, OutFilters, Pedal, Reverb,
    ReverbControls,
};
use amp_ir::{CabShared, CabStage, LevelShared, LevelStage};
use amp_ui::BlockKind;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, FromSample, Sample, SampleFormat, SizedSample, StreamConfig,
    SupportedStreamConfigRange,
};

use crate::settings::Audio;

/// Sample rates offered when a device supports them.
pub const RATES: [u32; 4] = [44_100, 48_000, 88_200, 96_000];

/// The longest block the output callback processes at once; longer callbacks are split.
const BLOCK: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub name: String,
    pub channels: u16,
    pub rates: Vec<u32>,
}

fn describe(name: String, configs: Vec<SupportedStreamConfigRange>) -> DeviceInfo {
    let channels = configs.iter().map(|c| c.channels()).max().unwrap_or(0);
    let rates = RATES
        .iter()
        .copied()
        .filter(|&r| {
            configs
                .iter()
                .any(|c| (c.min_sample_rate().0..=c.max_sample_rate().0).contains(&r))
        })
        .collect();
    DeviceInfo {
        name,
        channels,
        rates,
    }
}

pub fn inputs() -> Vec<DeviceInfo> {
    let host = cpal::default_host();
    host.input_devices()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let name = d.name().ok()?;
            let configs: Vec<_> = d.supported_input_configs().ok()?.collect();
            (!configs.is_empty()).then(|| describe(name, configs))
        })
        .collect()
}

pub fn outputs() -> Vec<DeviceInfo> {
    let host = cpal::default_host();
    host.output_devices()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let name = d.name().ok()?;
            let configs: Vec<_> = d.supported_output_configs().ok()?.collect();
            (!configs.is_empty()).then(|| describe(name, configs))
        })
        .collect()
}

/// What the window and the audio callbacks share.
/// The amp's controls and switches, as the audio thread needs them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Live {
    pub controls: Controls,
    pub cab: bool,
    /// The delay, after the cabinet.
    pub delay: DelayControls,
    /// The reverb block, after the cabinet.
    pub reverb: ReverbControls,
    /// The Out block's filters, after the effects.
    pub filters: FilterControls,
    /// The blocks' order ([`amp_ui::Grid::pack_row`]); the reverb is always last.
    pub row: u32,
}

pub struct Shared {
    /// What the window sets; the output callback reads it with `try_lock` (a busy lock keeps
    /// the previous values for one block).
    pub controls: Mutex<Live>,
    pub cab: CabShared,
    pub levels: LevelShared,
    /// Peaks since the window last looked, as `f32` bits (non-negative, so `fetch_max` works).
    in_peak: AtomicU32,
    out_peak: AtomicU32,
    /// Blocks the output had to fill with silence because the input was late.
    pub dropouts: AtomicU32,
    /// The last stream error, for the window.
    pub error: Mutex<Option<String>>,
}

impl Shared {
    pub fn new(live: Live) -> Self {
        Self {
            controls: Mutex::new(live),
            cab: CabShared::default(),
            levels: LevelShared::default(),
            in_peak: AtomicU32::new(0),
            out_peak: AtomicU32::new(0),
            dropouts: AtomicU32::new(0),
            error: Mutex::new(None),
        }
    }

    /// Input and output peaks since the last call, then reset.
    pub fn take_peaks(&self) -> (f32, f32) {
        (
            f32::from_bits(self.in_peak.swap(0, Ordering::Relaxed)),
            f32::from_bits(self.out_peak.swap(0, Ordering::Relaxed)),
        )
    }

    fn report(&self, err: impl std::fmt::Display) {
        if let Ok(mut e) = self.error.try_lock() {
            *e = Some(err.to_string());
        }
    }
}

/// What actually opened.
#[derive(Debug, Clone, PartialEq)]
pub struct Running {
    pub input: String,
    pub output: String,
    pub input_channels: u16,
    pub output_channels: u16,
    pub sample_rate: u32,
    /// `None` when the device refused the requested size and chose its own.
    pub buffer: Option<u32>,
    /// Input buffer + ring priming + output buffer, in ms (the converters add a little more).
    pub latency_ms: f32,
}

pub struct Engine {
    _input: cpal::Stream,
    _output: cpal::Stream,
    pub running: Running,
}

fn find(devices: impl Iterator<Item = Device>, name: &Option<String>) -> Option<Device> {
    let name = name.as_ref()?;
    devices
        .into_iter()
        .find(|d| d.name().is_ok_and(|n| n == *name))
}

/// The config with the most channels at `rate`, preferring `f32` samples.
fn pick(
    configs: impl Iterator<Item = SupportedStreamConfigRange>,
    rate: u32,
) -> Option<SupportedStreamConfigRange> {
    configs
        .filter(|c| (c.min_sample_rate().0..=c.max_sample_rate().0).contains(&rate))
        .max_by_key(|c| (c.channels(), c.sample_format() == SampleFormat::F32))
}

impl Engine {
    pub fn start(audio: &Audio, shared: Arc<Shared>) -> Result<Engine, String> {
        let host = cpal::default_host();
        let input = find(
            host.input_devices().map_err(|e| e.to_string())?,
            &audio.input,
        )
        .or_else(|| host.default_input_device())
        .ok_or("No audio input device")?;
        let output = find(
            host.output_devices().map_err(|e| e.to_string())?,
            &audio.output,
        )
        .or_else(|| host.default_output_device())
        .ok_or("No audio output device")?;
        let input_name = input.name().unwrap_or_default();
        let output_name = output.name().unwrap_or_default();

        let rate = match audio.sample_rate {
            Some(r) => r,
            None => {
                input
                    .default_input_config()
                    .map_err(|e| format!("{input_name}: {e}"))?
                    .sample_rate()
                    .0
            }
        };
        let in_cfg = pick(
            input
                .supported_input_configs()
                .map_err(|e| format!("{input_name}: {e}"))?,
            rate,
        )
        .ok_or_else(|| format!("{input_name} does not record at {rate} Hz"))?;
        let out_cfg = pick(
            output
                .supported_output_configs()
                .map_err(|e| format!("{output_name}: {e}"))?,
            rate,
        )
        .ok_or_else(|| format!("{output_name} does not play at {rate} Hz"))?;
        let in_channels = in_cfg.channels();
        let out_channels = out_cfg.channels();
        if audio.input_channel >= in_channels as usize {
            return Err(format!(
                "{input_name} has {in_channels} inputs: input {} does not exist",
                audio.input_channel + 1
            ));
        }
        if audio.output_channel >= out_channels as usize {
            return Err(format!(
                "{output_name} has {out_channels} outputs: output {} does not exist",
                audio.output_channel + 1
            ));
        }

        let buffer = audio.buffer.max(16);
        let prime = buffer as usize;
        shared.cab.sample_rate.store(rate, Ordering::Relaxed);
        let live = *shared.controls.lock().unwrap_or_else(|e| e.into_inner());
        let controls = live.controls;

        // Fresh state for each attempt: a fixed buffer size first, then the device's own.
        let states = || {
            // The ring holds the guitar's channel for a few buffers; beyond that (two devices
            // drifting apart) the output skips ahead.
            let (producer, consumer) = rtrb::RingBuffer::new(8 * prime + 4 * BLOCK);
            let mut amp = Amp::new(rate as f32);
            amp.set_sample_rate(rate as f32);
            amp.set_controls(controls);
            amp.reset();
            let mut gate = NoiseGate::new(rate as f32);
            gate.set_controls(controls.gate);
            gate.reset();
            let mut pedal = Pedal::new(rate as f32);
            pedal.set_oversampling(amp.oversampling());
            pedal.set_controls(controls.overdrive, controls.input_db);
            pedal.reset();
            let input = InputState {
                producer,
                channels: in_channels as usize,
                channel: audio.input_channel,
                shared: shared.clone(),
            };
            let output = OutputState {
                gate,
                pedal,
                row: live.row,
                amp,
                cab: CabStage::new(rate as f32, BLOCK),
                cab_on: live.cab,
                delay: {
                    let mut d = Delay::new(rate as f32);
                    d.set_controls(live.delay);
                    d.reset();
                    d
                },
                reverb: {
                    let mut r = Reverb::new(rate as f32);
                    r.set_controls(live.reverb);
                    r.reset();
                    r
                },
                out_filters: std::array::from_fn(|_| {
                    let mut f = OutFilters::new(rate as f32);
                    f.set_controls(live.filters);
                    f.reset();
                    f
                }),
                levels: LevelStage::new(rate as f32),
                consumer,
                mono: vec![0.0; BLOCK],
                right: vec![0.0; BLOCK],
                prime,
                priming: true,
                channels: out_channels as usize,
                first: audio.output_channel,
                shared: shared.clone(),
            };
            (input, output)
        };
        let attempt = |size: BufferSize| {
            let config = |channels| StreamConfig {
                channels,
                sample_rate: cpal::SampleRate(rate),
                buffer_size: size,
            };
            let (in_state, out_state) = states();
            let i = build_input(
                &input,
                &config(in_channels),
                in_cfg.sample_format(),
                in_state,
            )?;
            let o = build_output(
                &output,
                &config(out_channels),
                out_cfg.sample_format(),
                out_state,
            )?;
            Ok::<_, String>((i, o))
        };
        let (fixed, (in_stream, out_stream)) = match attempt(BufferSize::Fixed(buffer)) {
            Ok(streams) => (true, streams),
            Err(_) => (false, attempt(BufferSize::Default)?),
        };
        out_stream
            .play()
            .map_err(|e| format!("{output_name}: {e}"))?;
        in_stream.play().map_err(|e| format!("{input_name}: {e}"))?;

        let latency_ms = 1000.0 * (3 * prime) as f32 / rate as f32;
        Ok(Engine {
            _input: in_stream,
            _output: out_stream,
            running: Running {
                input: input_name,
                output: output_name,
                input_channels: in_channels,
                output_channels: out_channels,
                sample_rate: rate,
                buffer: fixed.then_some(buffer),
                latency_ms,
            },
        })
    }
}

/// State moved into the input callback.
struct InputState {
    producer: rtrb::Producer<f32>,
    channels: usize,
    channel: usize,
    shared: Arc<Shared>,
}

struct OutputState {
    /// The In block's gate, first.
    gate: NoiseGate,
    pedal: Pedal,
    /// The blocks' order, as [`Live::row`].
    row: u32,
    amp: Amp,
    cab: CabStage,
    cab_on: bool,
    delay: Delay,
    reverb: Reverb,
    /// The Out block's filters, left and right.
    out_filters: [OutFilters; 2],
    levels: LevelStage,
    consumer: rtrb::Consumer<f32>,
    /// The guitar, then the left side.
    mono: Vec<f32>,
    /// The right side, after the reverb.
    right: Vec<f32>,
    /// Samples the ring must hold before the output starts (again) after running dry.
    prime: usize,
    priming: bool,
    channels: usize,
    first: usize,
    shared: Arc<Shared>,
}

impl InputState {
    fn process<T>(&mut self, data: &[T])
    where
        T: Sample,
        f32: FromSample<T>,
    {
        let mut peak = 0.0f32;
        for frame in data.chunks_exact(self.channels) {
            let v = f32::from_sample(frame[self.channel]);
            peak = peak.max(v.abs());
            // A full ring means the output stopped: drop the sample.
            let _ = self.producer.push(v);
        }
        self.shared
            .in_peak
            .fetch_max(peak.to_bits(), Ordering::Relaxed);
    }
}

impl OutputState {
    fn process<T>(&mut self, data: &mut [T])
    where
        T: SizedSample + FromSample<f32>,
    {
        if let Ok(live) = self.shared.controls.try_lock() {
            self.gate.set_controls(live.controls.gate);
            self.pedal
                .set_controls(live.controls.overdrive, live.controls.input_db);
            self.row = live.row;
            self.amp.set_controls(live.controls);
            self.cab_on = live.cab;
            self.delay.set_controls(live.delay);
            self.reverb.set_controls(live.reverb);
            for f in &mut self.out_filters {
                f.set_controls(live.filters);
            }
        }
        self.cab.take_new(&self.shared.cab);

        let frames = data.len() / self.channels;
        if self.priming {
            if self.consumer.slots() >= self.prime {
                self.priming = false;
            } else {
                data.fill(T::EQUILIBRIUM);
                return;
            }
        }
        // Two devices on separate clocks drift: keep the ring near one buffer.
        let excess = self
            .consumer
            .slots()
            .saturating_sub(4 * self.prime + frames);
        if excess > 0 {
            if let Ok(chunk) = self.consumer.read_chunk(excess) {
                chunk.commit_all();
            }
        }

        let mut peak = 0.0f32;
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(BLOCK);
            let mono = &mut self.mono[..n];
            let got = n.min(self.consumer.slots());
            if let Ok(chunk) = self.consumer.read_chunk(got) {
                let (a, b) = chunk.as_slices();
                mono[..a.len()].copy_from_slice(a);
                mono[a.len()..got].copy_from_slice(b);
                chunk.commit_all();
            }
            if got < n {
                mono[got..].fill(0.0);
                self.priming = true;
                self.shared.dropouts.fetch_add(1, Ordering::Relaxed);
            }
            self.levels.before(mono, &self.shared.levels);
            self.gate.process(mono);
            for kind in BlockKind::unpack_row(self.row) {
                match kind {
                    BlockKind::Overdrive => self.pedal.process(mono),
                    BlockKind::Amp => self.amp.process(mono),
                    BlockKind::Cab => self.cab.process(mono, self.cab_on),
                    BlockKind::Delay => self.delay.process(mono),
                    BlockKind::Reverb => {}
                }
            }
            let right = &mut self.right[..n];
            // The reverb's wet signal is stereo on the output pair.
            self.reverb.process_stereo(mono, right);
            self.out_filters[0].process(mono);
            self.out_filters[1].process(right);
            self.levels.after(mono, &self.shared.levels);
            let out = &mut data[done * self.channels..(done + n) * self.channels];
            for ((frame, &l), &r) in out
                .chunks_exact_mut(self.channels)
                .zip(mono.iter())
                .zip(right.iter())
            {
                peak = peak.max(l.abs()).max(r.abs());
                for (k, s) in frame.iter_mut().enumerate() {
                    *s = if k == self.first {
                        T::from_sample(l)
                    } else if k == self.first + 1 {
                        T::from_sample(r)
                    } else {
                        T::EQUILIBRIUM
                    };
                }
            }
            done += n;
        }
        // Frames left over when the length is not a multiple of the channel count.
        data[frames * self.channels..].fill(T::EQUILIBRIUM);
        self.shared
            .out_peak
            .fetch_max(peak.to_bits(), Ordering::Relaxed);
    }
}

fn build_input(
    device: &Device,
    config: &StreamConfig,
    format: SampleFormat,
    mut state: InputState,
) -> Result<cpal::Stream, String> {
    let shared = state.shared.clone();
    let on_error = move |e: cpal::StreamError| shared.report(e);
    macro_rules! build {
        ($t:ty) => {
            device.build_input_stream(
                config,
                move |data: &[$t], _: &cpal::InputCallbackInfo| state.process(data),
                on_error,
                None,
            )
        };
    }
    match format {
        SampleFormat::F32 => build!(f32),
        SampleFormat::I16 => build!(i16),
        SampleFormat::I32 => build!(i32),
        other => return Err(format!("unsupported input sample format {other}")),
    }
    .map_err(|e| e.to_string())
}

fn build_output(
    device: &Device,
    config: &StreamConfig,
    format: SampleFormat,
    mut state: OutputState,
) -> Result<cpal::Stream, String> {
    let shared = state.shared.clone();
    let on_error = move |e: cpal::StreamError| shared.report(e);
    macro_rules! build {
        ($t:ty) => {
            device.build_output_stream(
                config,
                move |data: &mut [$t], _: &cpal::OutputCallbackInfo| state.process(data),
                on_error,
                None,
            )
        };
    }
    match format {
        SampleFormat::F32 => build!(f32),
        SampleFormat::I16 => build!(i16),
        SampleFormat::I32 => build!(i32),
        other => return Err(format!("unsupported output sample format {other}")),
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The guitar's channel, and only it, reaches the chosen output pair; other outputs stay
    /// silent, and the output waits for the ring to prime.
    #[test]
    fn routes_one_input_channel_to_one_output_pair() {
        let shared = Arc::new(Shared::new(Live {
            controls: Controls::default(),
            cab: false,
            delay: DelayControls::default(),
            reverb: ReverbControls::default(),
            filters: FilterControls::default(),
            row: amp_ui::Grid::default().pack_row(),
        }));
        let (producer, consumer) = rtrb::RingBuffer::new(8192);
        let mut input = InputState {
            producer,
            channels: 3,
            channel: 2,
            shared: shared.clone(),
        };
        let mut amp = Amp::new(48_000.0);
        amp.set_controls(Controls::default());
        amp.reset();
        let mut output = OutputState {
            gate: NoiseGate::new(48_000.0),
            pedal: Pedal::new(48_000.0),
            row: amp_ui::Grid::default().pack_row(),
            amp,
            cab: CabStage::new(48_000.0, BLOCK),
            cab_on: false,
            delay: Delay::new(48_000.0),
            reverb: Reverb::new(48_000.0),
            out_filters: [OutFilters::new(48_000.0), OutFilters::new(48_000.0)],
            levels: LevelStage::new(48_000.0),
            consumer,
            mono: vec![0.0; BLOCK],
            right: vec![0.0; BLOCK],
            prime: 64,
            priming: true,
            channels: 4,
            first: 2,
            shared: shared.clone(),
        };

        // Loud on inputs 1 and 2, silence on input 3 (the guitar's): the amp stays quiet.
        let frames = 256;
        let loud: Vec<f32> = (0..frames)
            .flat_map(|i| {
                let v = (i as f32 * 0.3).sin() * 0.5;
                [v, -v, 0.0]
            })
            .collect();
        let mut out = vec![1.0f32; 64 * 4];
        output.process(&mut out);
        assert!(out.iter().all(|&s| s == 0.0), "silent while priming");
        input.process(&loud);
        let mut out = vec![1.0f32; frames * 4];
        output.process(&mut out);
        assert!(out.iter().all(|s| s.abs() < 1e-3), "other inputs leak");

        // A tone on input 3 comes out on outputs 3 and 4, identical, and nowhere else.
        let tone: Vec<f32> = (0..4096)
            .flat_map(|i| [0.0, 0.0, (i as f32 * 0.05).sin() * 0.3])
            .collect();
        input.process(&tone);
        let mut out = vec![0.0f32; 2048 * 4];
        output.process(&mut out);
        let mut energy = 0.0;
        for frame in out.chunks_exact(4) {
            assert_eq!(frame[0], 0.0);
            assert_eq!(frame[1], 0.0);
            assert_eq!(frame[2], frame[3]);
            energy += frame[2] * frame[2];
        }
        assert!(energy > 1.0, "the guitar does not come through: {energy}");
        let (in_peak, out_peak) = shared.take_peaks();
        assert!(in_peak > 0.29 && in_peak <= 0.3, "{in_peak}");
        assert!(out_peak > 0.0);
        assert_eq!(shared.dropouts.load(Ordering::Relaxed), 0);
    }
}
