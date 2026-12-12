//! Automatic levels for the plugin and the app: the window asks for an Input calibration and
//! reads the result; the audio thread listens, and applies the automatic output gain.
//!
//! The hand-over is atomics only, so the audio thread never waits.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use amp_core::{AutoOutput, Calibration, InputCalibrator};

const IDLE: u8 = 0;
const LISTENING: u8 = 1;
const DONE: u8 = 2;
const SILENT: u8 = 3;

/// What the window shows about the calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CalibrationState {
    Idle,
    /// Listening; the fraction of the time gone.
    Listening(f32),
    /// Finished: [`LevelShared::take_calibration`] hands the result over.
    Finished,
}

/// Between the window and the audio thread.
#[derive(Debug, Default)]
pub struct LevelShared {
    request: AtomicBool,
    state: AtomicU8,
    progress: AtomicU32,
    result_db: AtomicU32,
    auto_db: AtomicU32,
}

impl LevelShared {
    /// Ask the audio thread to listen for [`amp_core::CALIBRATION_SECONDS`].
    pub fn start_calibration(&self) {
        self.progress.store(0, Ordering::Relaxed);
        self.state.store(LISTENING, Ordering::Release);
        self.request.store(true, Ordering::Release);
    }

    pub fn state(&self) -> CalibrationState {
        match self.state.load(Ordering::Acquire) {
            LISTENING => {
                CalibrationState::Listening(f32::from_bits(self.progress.load(Ordering::Relaxed)))
            }
            DONE | SILENT => CalibrationState::Finished,
            _ => CalibrationState::Idle,
        }
    }

    /// The finished calibration's result, once; then back to idle.
    pub fn take_calibration(&self) -> Option<Calibration> {
        match self.state.load(Ordering::Acquire) {
            DONE => {
                self.state.store(IDLE, Ordering::Relaxed);
                Some(Calibration::InputDb(f32::from_bits(
                    self.result_db.load(Ordering::Relaxed),
                )))
            }
            SILENT => {
                self.state.store(IDLE, Ordering::Relaxed);
                Some(Calibration::Silent)
            }
            _ => None,
        }
    }

    /// The automatic output gain being applied, in dB.
    pub fn auto_output_db(&self) -> f32 {
        f32::from_bits(self.auto_db.load(Ordering::Relaxed))
    }
}

/// The audio thread's side. Real-time safe.
#[derive(Debug)]
pub struct LevelStage {
    sample_rate: f32,
    calibrator: InputCalibrator,
    auto: AutoOutput,
}

impl LevelStage {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            calibrator: InputCalibrator::default(),
            auto: AutoOutput::new(sample_rate),
        }
    }

    pub fn reset(&mut self) {
        self.auto.reset();
    }

    /// Call with the raw guitar block, before the Input gain and the amp.
    pub fn before(&mut self, raw: &[f32], shared: &LevelShared) {
        if shared.request.swap(false, Ordering::Acquire) {
            self.calibrator.start(self.sample_rate);
        }
        if self.calibrator.is_running() {
            let result = self.calibrator.feed(raw);
            shared
                .progress
                .store(self.calibrator.progress().to_bits(), Ordering::Relaxed);
            match result {
                Some(Calibration::InputDb(db)) => {
                    shared.result_db.store(db.to_bits(), Ordering::Relaxed);
                    shared.state.store(DONE, Ordering::Release);
                }
                Some(Calibration::Silent) => shared.state.store(SILENT, Ordering::Release),
                None => {}
            }
        }
        self.auto.measure_input(raw);
    }

    /// Call with the finished block (after the cabinet): applies the automatic output gain when
    /// `auto_output` is on. `output_db` is the Output knob, already in the block: with the
    /// automatic gain on, 0 dB is unity with the guitar.
    pub fn after(
        &mut self,
        block: &mut [f32],
        auto_output: bool,
        output_db: f32,
        shared: &LevelShared,
    ) {
        self.auto.process(block, auto_output, output_db);
        shared
            .auto_db
            .store(self.auto.gain_db().to_bits(), Ordering::Relaxed);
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
}
