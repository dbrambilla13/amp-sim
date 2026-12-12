//! The cabinet IR: which file, loading it off the audio thread, and handing it to `process`.
//!
//! IRs live in one folder ([`ir_dir`]); the plugin saves the chosen file's name with the
//! project. Loading (reading, resampling, building the [`Cabinet`]) happens on the GUI thread or
//! in `initialize`, never in `process`. The audio thread picks a new cabinet up from [`CabSlot`]
//! with `try_lock` and leaves the old one there, so it never blocks and never frees memory.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, RwLock};

use amp_core::{Cabinet, MAX_IR_SECONDS, prepare_ir};

/// The folder the IR list is read from: `~/Music/Amp Sim/IR`, or `AMP_SIM_IR_DIR` if set.
pub fn ir_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("AMP_SIM_IR_DIR") {
        return PathBuf::from(dir);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("Music").join("Amp Sim").join("IR")
}

/// The `.wav` files in `dir`, sorted by name. Creates the folder if it is missing, so that it is
/// there to be opened and filled.
pub fn list_irs(dir: &Path) -> Vec<String> {
    let _ = std::fs::create_dir_all(dir);
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.to_lowercase().ends_with(".wav") && !n.starts_with('.'))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// Read a WAV as mono (channels averaged) with its sample rate.
fn read_mono(path: &Path) -> Result<(Vec<f32>, u32), String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    let channels = spec.channels.max(1) as usize;
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?,
        hound::SampleFormat::Int => {
            if spec.bits_per_sample == 0 || spec.bits_per_sample > 32 {
                return Err(format!("unsupported bit depth {}", spec.bits_per_sample));
            }
            let scale = 1.0 / (1u64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 * scale))
                .collect::<Result<_, _>>()
                .map_err(|e| e.to_string())?
        }
    };
    // Cabinet IRs are short: refuse anything over a minute before averaging it.
    if interleaved.len() / channels > 60 * spec.sample_rate as usize {
        return Err("too long for a cabinet IR".into());
    }
    let mono = interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    Ok((mono, spec.sample_rate))
}

/// Load `name` from `dir` for a stream at `sample_rate`.
pub fn load(dir: &Path, name: &str, sample_rate: u32) -> Result<Cabinet, String> {
    let (ir, rate) = read_mono(&dir.join(name))?;
    let ir = prepare_ir(ir, rate, sample_rate).map_err(|e| e.to_string())?;
    Ok(Cabinet::new(&ir))
}

/// A cabinet waiting for the audio thread, or the one it replaced.
#[derive(Default)]
pub struct Slot {
    pub cab: Option<Box<Cabinet>>,
    /// `cab` is new: the audio thread should take it.
    pub fresh: bool,
}

/// What the plugin, its window and the audio thread share about the cabinet.
#[derive(Default)]
pub struct CabShared {
    pub slot: Mutex<Slot>,
    /// The stream's sample rate, set in `initialize`, for loads from the window.
    pub sample_rate: AtomicU32,
    /// One line for the window: what is loaded, or what went wrong.
    pub status: RwLock<String>,
}

impl CabShared {
    /// Load `name` (or nothing, if empty) and offer it to the audio thread. Runs on the GUI
    /// thread; drops whatever cabinet the audio thread left behind.
    pub fn select(&self, dir: &Path, name: &str) {
        let rate = self.sample_rate.load(Ordering::Relaxed);
        let cab = if name.is_empty() || rate == 0 {
            self.set_status(String::new());
            None
        } else {
            match load(dir, name, rate) {
                Ok(cab) => {
                    self.set_status(describe(&cab, rate));
                    Some(Box::new(cab))
                }
                Err(err) => {
                    self.set_status(format!("{name}: {err}"));
                    None
                }
            }
        };
        let old = {
            let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
            slot.fresh = true;
            std::mem::replace(&mut slot.cab, cab)
        };
        drop(old);
    }

    /// Drop a cabinet the audio thread has finished with. Cheap; called every frame.
    pub fn collect(&self) {
        let old = match self.slot.try_lock() {
            Ok(mut slot) if !slot.fresh => slot.cab.take(),
            _ => None,
        };
        drop(old);
    }

    pub fn set_status(&self, status: String) {
        *self.status.write().unwrap_or_else(|e| e.into_inner()) = status;
    }

    pub fn status(&self) -> String {
        self.status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

pub fn describe(cab: &Cabinet, sample_rate: u32) -> String {
    let ms = 1000.0 * cab.len() as f32 / sample_rate as f32;
    let cut = if cab.len() as f32 >= MAX_IR_SECONDS * sample_rate as f32 {
        " (cut)"
    } else {
        ""
    };
    format!("{ms:.0} ms at {:.1} kHz{cut}", sample_rate as f32 / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, samples: &[f32], rate: u32) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: rate,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(path, spec).unwrap();
        for &s in samples {
            w.write_sample((s * 8_388_607.0) as i32).unwrap();
        }
        w.finalize().unwrap();
    }

    #[test]
    fn lists_loads_and_hands_over() {
        let dir = std::env::temp_dir().join(format!("amp-sim-ir-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(list_irs(&dir).is_empty());
        let ir: Vec<f32> = (0..2000)
            .map(|i| (-(i as f32) / 200.0).exp() * 0.5)
            .collect();
        write_wav(&dir.join("b.wav"), &ir, 44_100);
        write_wav(&dir.join("A.WAV"), &ir, 48_000);
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        assert_eq!(list_irs(&dir), ["A.WAV", "b.wav"]);

        let shared = CabShared::default();
        shared.sample_rate.store(48_000, Ordering::Relaxed);
        shared.select(&dir, "b.wav");
        assert!(
            shared.status().contains("ms at 48.0 kHz"),
            "{}",
            shared.status()
        );
        {
            let slot = shared.slot.lock().unwrap();
            assert!(slot.fresh);
            // Resampled from 44.1 to 48 kHz.
            assert_eq!(slot.cab.as_ref().unwrap().len(), 2177);
        }
        shared.select(&dir, "missing.wav");
        assert!(shared.status().starts_with("missing.wav:"));
        assert!(shared.slot.lock().unwrap().cab.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
