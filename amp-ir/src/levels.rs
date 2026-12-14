//! Automatic Input and Output levels for the plugin and the app: the window asks for a
//! calibration and reads the result; the audio thread listens.
//!
//! The hand-over is atomics only, so the audio thread never waits.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use amp_core::{Calibration, InputCalibrator, OutputCalibrator};

const IDLE: u8 = 0;
const LISTENING: u8 = 1;
const DONE: u8 = 2;
const SILENT: u8 = 3;

/// What the window shows about a calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CalibrationState {
    Idle,
    /// Listening; the fraction of the time gone.
    Listening(f32),
    /// Finished: [`LevelShared::take_calibration`] hands the result over.
    Finished,
}

/// One calibration's hand-over: asked by the window, answered by the audio thread.
#[derive(Debug, Default)]
struct Slot {
    request: AtomicBool,
    state: AtomicU8,
    progress: AtomicU32,
    result_db: AtomicU32,
}

impl Slot {
    fn start(&self) {
        self.progress.store(0, Ordering::Relaxed);
        self.state.store(LISTENING, Ordering::Release);
        self.request.store(true, Ordering::Release);
    }

    fn state(&self) -> CalibrationState {
        match self.state.load(Ordering::Acquire) {
            LISTENING => {
                CalibrationState::Listening(f32::from_bits(self.progress.load(Ordering::Relaxed)))
            }
            DONE | SILENT => CalibrationState::Finished,
            _ => CalibrationState::Idle,
        }
    }

    /// The result once (`Ok(db)` or `Err(())` for silence), then back to idle.
    fn take(&self) -> Option<Result<f32, ()>> {
        let result = match self.state.load(Ordering::Acquire) {
            DONE => Ok(f32::from_bits(self.result_db.load(Ordering::Relaxed))),
            SILENT => Err(()),
            _ => return None,
        };
        self.state.store(IDLE, Ordering::Relaxed);
        Some(result)
    }

    /// Audio thread: publish progress and, once there is one, the result.
    fn publish(&self, progress: f32, result: Option<Calibration>) {
        self.progress.store(progress.to_bits(), Ordering::Relaxed);
        match result {
            Some(Calibration::InputDb(db) | Calibration::OutputChangeDb(db)) => {
                self.result_db.store(db.to_bits(), Ordering::Relaxed);
                self.state.store(DONE, Ordering::Release);
            }
            Some(Calibration::Silent) => self.state.store(SILENT, Ordering::Release),
            None => {}
        }
    }
}

/// Between the window and the audio thread: the Input calibration and the Output one.
#[derive(Debug, Default)]
pub struct LevelShared {
    input: Slot,
    output: Slot,
}

impl LevelShared {
    /// Ask the audio thread to listen to the guitar for [`amp_core::CALIBRATION_SECONDS`].
    pub fn start_calibration(&self) {
        self.input.start();
    }

    pub fn state(&self) -> CalibrationState {
        self.input.state()
    }

    /// Ask the audio thread to listen to the output for [`amp_core::CALIBRATION_SECONDS`].
    pub fn start_output_calibration(&self) {
        self.output.start();
    }

    pub fn output_state(&self) -> CalibrationState {
        self.output.state()
    }

    /// A finished calibration's result, once; then back to idle. The Input's first.
    pub fn take_calibration(&self) -> Option<Calibration> {
        if let Some(r) = self.input.take() {
            return Some(r.map_or(Calibration::Silent, Calibration::InputDb));
        }
        self.output
            .take()
            .map(|r| r.map_or(Calibration::Silent, Calibration::OutputChangeDb))
    }
}

/// The audio thread's side. Real-time safe.
#[derive(Debug)]
pub struct LevelStage {
    sample_rate: f32,
    input: InputCalibrator,
    output: OutputCalibrator,
}

impl LevelStage {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            input: InputCalibrator::default(),
            output: OutputCalibrator::default(),
        }
    }

    /// Call with the raw guitar block, before the Input gain and the amp.
    pub fn before(&mut self, raw: &[f32], shared: &LevelShared) {
        if shared.input.request.swap(false, Ordering::Acquire) {
            self.input.start(self.sample_rate);
        }
        if self.input.is_running() {
            let result = self.input.feed(raw);
            shared.input.publish(self.input.progress(), result);
        }
    }

    /// Call with the block that goes out, after the amp and the cabinet.
    pub fn after(&mut self, out: &[f32], shared: &LevelShared) {
        if shared.output.request.swap(false, Ordering::Acquire) {
            self.output.start(self.sample_rate);
        }
        if self.output.is_running() {
            let result = self.output.feed(out);
            shared.output.publish(self.output.progress(), result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibration_round_trip() {
        let shared = LevelShared::default();
        let mut stage = LevelStage::new(1_000.0);
        assert_eq!(shared.state(), CalibrationState::Idle);
        shared.start_calibration();
        assert!(matches!(shared.state(), CalibrationState::Listening(_)));
        let block = [0.5f32; 100];
        for _ in 0..(amp_core::CALIBRATION_SECONDS as usize * 10) {
            stage.before(&block, &shared);
        }
        assert_eq!(shared.state(), CalibrationState::Finished);
        let Some(Calibration::InputDb(db)) = shared.take_calibration() else {
            panic!("no result");
        };
        assert!((db - 6.02).abs() < 0.05, "{db}");
        assert_eq!(shared.take_calibration(), None);
        assert_eq!(shared.state(), CalibrationState::Idle);
    }

    #[test]
    fn output_calibration_round_trip() {
        let shared = LevelShared::default();
        let mut stage = LevelStage::new(48_000.0);
        shared.start_output_calibration();
        assert!(matches!(
            shared.output_state(),
            CalibrationState::Listening(_)
        ));
        assert_eq!(shared.state(), CalibrationState::Idle);
        let block: Vec<f32> = (0..480)
            .map(|i| (std::f32::consts::TAU * 1_000.0 * i as f32 / 48_000.0).sin())
            .collect();
        for _ in 0..(amp_core::CALIBRATION_SECONDS as usize * 100) {
            stage.after(&block, &shared);
        }
        let Some(Calibration::OutputChangeDb(db)) = shared.take_calibration() else {
            panic!("no result");
        };
        assert!(
            (db as f64 - (amp_core::OUTPUT_TARGET_LUFS + 3.01)).abs() < 0.1,
            "{db}"
        );
        assert_eq!(shared.take_calibration(), None);
    }
}
