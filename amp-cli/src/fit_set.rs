//! Fit one archetype to several references at once: every capture of the same amp, each with
//! its own knob settings, sharing the circuit values. A circuit value that helps one capture
//! and hurts the others is no fit of the amp, only of that capture.
//!
//! The captures are listed in a manifest, one per line:
//!
//! ```text
//! # A JCM800 2203 at three Gain settings.
//! archetype lead
//! speaker-load off
//! free drive mismatch
//! capture g1  jcm800/G1.probe.wav  gain=1  master=6 input=-1.5 free=input
//! capture g5  jcm800/G5.probe.wav  gain=5  master=6 input=-1.5 free=input
//! capture g10 jcm800/G10.probe.wav gain=10 master=6 input=-1.5 free=input
//! ```
//!
//! `free` on its own line lists the circuit values the captures share; `free=` on a capture
//! lists what that capture moves alone (its input, a knob whose position is not known). Paths
//! are relative to the manifest. Every capture is the reference's render of `probe`'s signal.
//!
//! The score is the worst capture's distance plus 0.3 times the mean: the fit cannot buy a
//! better average by giving up one capture. A move of one capture's own value renders only that
//! capture again, so per-capture inputs cost little.

use std::fmt::Write as _;
use std::path::Path;

use amp_core::{Archetype, Chain, Factor};
use anyhow::{Context, Result, bail};

use crate::fit::{Param, Setup, Values, render};
use crate::probe::{self, Profile};

/// How much the mean counts next to the worst capture.
const MEAN_WEIGHT: f64 = 0.3;
/// The search stops once every step is this fraction of its first step.
const FINEST: f64 = 1.0 / 8.0;

pub struct Capture {
    pub name: String,
    pub reference: Profile,
    pub values: Values,
    /// What this capture moves alone.
    pub free: Vec<Param>,
}

pub struct Set {
    pub setup: Setup,
    /// Circuit values every capture shares.
    pub shared: Vec<Param>,
    pub captures: Vec<Capture>,
}

/// Read a manifest. `archetype` turns a name into an archetype; `read` loads a reference
/// recording (mono, with its sample rate).
pub fn parse(
    text: &str,
    dir: &Path,
    archetype: impl Fn(&str) -> Option<Archetype>,
    read: impl Fn(&Path) -> Result<(Vec<f32>, u32)>,
) -> Result<Set> {
    let mut found: Option<Archetype> = None;
    let (mut speaker_load, mut jumped) = (true, false);
    let mut shared = Vec::new();
    let mut lines = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut words = line.split_whitespace();
        let Some(key) = words.next() else { continue };
        let at = || format!("line {}", number + 1);
        match key {
            "archetype" => {
                let name = words
                    .next()
                    .with_context(|| format!("{}: archetype what?", at()))?;
                found = Some(
                    archetype(name)
                        .with_context(|| format!("{}: unknown archetype {name}", at()))?,
                );
            }
            "speaker-load" => speaker_load = words.next() != Some("off"),
            "jumped" => jumped = true,
            "free" => {
                for name in words {
                    let p = param(name).with_context(at)?;
                    if p.is_control() {
                        bail!(
                            "{}: {name} is per capture: put it in free= on each capture",
                            at()
                        );
                    }
                    shared.push(p);
                }
            }
            "capture" => lines.push((number + 1, words.map(str::to_string).collect::<Vec<_>>())),
            other => bail!("{}: unknown keyword {other}", at()),
        }
    }
    let archetype = found.context("the manifest needs an archetype line")?;
    if lines.is_empty() {
        bail!("the manifest has no capture lines");
    }
    let setup = Setup {
        archetype,
        jumped,
        speaker_load,
        oversampling: Factor::X2,
    };
    let mut captures = Vec::new();
    for (number, words) in lines {
        let at = || format!("line {number}");
        let [name, path, settings @ ..] = words.as_slice() else {
            bail!("{}: capture <name> <reference.wav> [knob=value ...]", at());
        };
        let path = dir.join(path);
        let (x, rate) = read(&path)?;
        if rate != probe::RATE {
            bail!("{}: {} is at {rate} Hz, not 48 kHz", at(), path.display());
        }
        let reference = Profile::analyse(&x).with_context(|| path.display().to_string())?;
        let mut values = Values::defaults(archetype);
        let mut free = Vec::new();
        for setting in settings {
            let (key, value) = setting
                .split_once('=')
                .with_context(|| format!("{}: {setting} is not key=value", at()))?;
            if key == "free" {
                for n in value.split(',') {
                    free.push(param(n).with_context(at)?);
                }
                continue;
            }
            let p = param(key).with_context(at)?;
            let v: f64 = value
                .parse()
                .with_context(|| format!("{}: {value} is not a number", at()))?;
            values.set(p, v);
        }
        captures.push(Capture {
            name: name.clone(),
            reference,
            values,
            free,
        });
    }
    Ok(Set {
        setup,
        shared,
        captures,
    })
}

fn param(name: &str) -> Result<Param> {
    Param::parse(name.trim()).with_context(|| format!("unknown parameter {name}"))
}

/// Distance of one capture with `values` (the probe's total, see [`probe::Distance::total`]).
pub fn distance(setup: &Setup, values: &Values, reference: &Profile) -> Result<f64> {
    let out = render(setup, values, &probe::signal(), probe::RATE);
    Ok(Profile::analyse(&out)?.distance(reference).total())
}

/// The fit's score for the captures' distances: the worst plus [`MEAN_WEIGHT`] times the mean.
pub fn objective(distances: &[f64]) -> f64 {
    let worst = distances.iter().copied().fold(0.0, f64::max);
    let mean = distances.iter().sum::<f64>() / distances.len().max(1) as f64;
    worst + MEAN_WEIGHT * mean
}

/// One trial move: a shared value for every capture, or one capture's own value.
#[derive(Clone, Copy)]
enum Move {
    Shared(Param, f64),
    Own(usize, Param, f64),
}

impl Set {
    fn with(&self, m: Move) -> Vec<Values> {
        self.captures
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let mut v = c.values.clone();
                match m {
                    Move::Shared(p, x) => v.set(p, x),
                    Move::Own(j, p, x) if j == i => v.set(p, x),
                    Move::Own(..) => {}
                }
                v
            })
            .collect()
    }

    /// Distances of every capture as they stand, in parallel.
    pub fn distances(&self) -> Result<Vec<f64>> {
        let jobs: Vec<(usize, Values)> = self
            .captures
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.values.clone()))
            .collect();
        let results = run(&self.setup, &self.captures, &jobs)?;
        Ok(results)
    }

    /// Coordinate search: every round tries one step up and down on every free value, keeps
    /// the best move and halves the steps when none helps. Prints its progress; returns the
    /// final distances.
    pub fn search(&mut self, rounds: usize) -> Result<Vec<f64>> {
        let mut current = self.distances()?;
        eprintln!("start: {}", self.status(&current));
        // One step per free value: the shared ones first, then each capture's own.
        let mut keys: Vec<(Option<usize>, Param)> =
            self.shared.iter().map(|&p| (None, p)).collect();
        for (i, c) in self.captures.iter().enumerate() {
            keys.extend(c.free.iter().map(|&p| (Some(i), p)));
        }
        let mut steps: Vec<f64> = keys.iter().map(|k| k.1.first_step()).collect();
        for round in 0..rounds {
            // Candidate moves, and the renders each needs (capture, values).
            let mut moves = Vec::new();
            let mut jobs = Vec::new();
            for (k, &(owner, p)) in keys.iter().enumerate() {
                let now = match owner {
                    Some(i) => self.captures[i].values.get(p),
                    None => self.captures[0].values.get(p),
                };
                for dir in [-1.0, 1.0] {
                    let m = match owner {
                        Some(i) => Move::Own(i, p, now + dir * steps[k]),
                        None => Move::Shared(p, now + dir * steps[k]),
                    };
                    let values = self.with(m);
                    let probe_capture = owner.unwrap_or(0);
                    if values[probe_capture].get(p) == now {
                        continue; // Clamped at its range.
                    }
                    let first = jobs.len();
                    for (i, v) in values.into_iter().enumerate() {
                        if owner.is_none_or(|o| o == i) {
                            jobs.push((i, v));
                        }
                    }
                    moves.push((k, m, first..jobs.len()));
                }
            }
            let results = run(&self.setup, &self.captures, &jobs)?;
            let best = moves
                .iter()
                .map(|(k, m, range)| {
                    let mut d = current.clone();
                    for j in range.clone() {
                        d[jobs[j].0] = results[j];
                    }
                    (objective(&d), *k, *m, d)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            match best {
                Some((score, k, m, d)) if score < objective(&current) - 1e-3 => {
                    let moved = self.with(m);
                    for (c, v) in self.captures.iter_mut().zip(moved) {
                        c.values = v;
                    }
                    current = d;
                    let (owner, p) = keys[k];
                    let who = owner.map_or("all".to_string(), |i| self.captures[i].name.clone());
                    let value = self.captures[owner.unwrap_or(0)].values.get(p);
                    eprintln!(
                        "round {round}: {} ({who}) -> {value:.3}  {}",
                        p.name(),
                        self.status(&current)
                    );
                }
                _ => {
                    let finest = keys
                        .iter()
                        .zip(&steps)
                        .all(|(k, s)| *s <= k.1.first_step() * FINEST + 1e-12);
                    if finest {
                        break;
                    }
                    for (s, k) in steps.iter_mut().zip(&keys) {
                        *s = (*s / 2.0).max(k.1.first_step() * FINEST);
                    }
                    eprintln!("round {round}: steps halved");
                }
            }
        }
        Ok(current)
    }

    /// The score and each capture's distance, on one line.
    pub fn status(&self, distances: &[f64]) -> String {
        let mut s = format!("score {:.3}:", objective(distances));
        for (c, d) in self.captures.iter().zip(distances) {
            let _ = write!(s, " {}={d:.2}", c.name);
        }
        s
    }

    /// The result: shared circuit values against the archetype's own, then each capture's
    /// settings as `amp-cli render` options.
    pub fn describe(&self) -> String {
        let chain = Chain::for_archetype(self.setup.archetype);
        let mut s = String::from("shared:");
        for &p in &self.shared {
            let v = self.captures[0].values.get(p);
            let now = p.of_chain(&chain).unwrap_or(f64::NAN);
            let _ = write!(s, " {} {v:.3} (now {now:.3})", p.name());
        }
        for c in &self.captures {
            let _ = write!(s, "\n{}: {}", c.name, c.values.describe(&self.setup));
        }
        s
    }
}

/// Render and score `jobs` (capture index, values) on every core.
fn run(setup: &Setup, captures: &[Capture], jobs: &[(usize, Values)]) -> Result<Vec<f64>> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out = Vec::with_capacity(jobs.len());
    for chunk in jobs.chunks(threads) {
        let results: Vec<Result<f64>> = std::thread::scope(|s| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|(i, v)| s.spawn(move || distance(setup, v, &captures[*i].reference)))
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("fit thread panicked"))
                .collect()
        });
        for r in results {
            out.push(r?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worst_capture_counts_most() {
        // Better on average but worse at its worst: not a better fit.
        assert!(objective(&[5.0, 5.0, 5.0]) < objective(&[2.0, 2.0, 8.0]));
        assert!((objective(&[4.0, 6.0]) - (6.0 + 0.3 * 5.0)).abs() < 1e-12);
    }

    #[test]
    fn a_manifest_reads_shared_and_own_values() {
        let text = "\
# two captures
archetype lead
speaker-load off
free drive mismatch
capture a a.wav gain=1 master=6 input=-1.5 free=input
capture b b.wav gain=10 free=input,treble
";
        let wire = probe::signal();
        let set = parse(
            text,
            Path::new("/refs"),
            |n| (n == "lead").then_some(Archetype::BritishLead),
            |p| {
                assert!(p.starts_with("/refs"));
                Ok((wire.clone(), probe::RATE))
            },
        )
        .unwrap();
        assert_eq!(set.setup.archetype, Archetype::BritishLead);
        assert!(!set.setup.speaker_load);
        assert_eq!(set.shared, vec![Param::Drive, Param::Mismatch]);
        let [a, b] = set.captures.as_slice() else {
            panic!("two captures")
        };
        assert_eq!(
            (a.values.get(Param::Gain), a.values.get(Param::Input)),
            (1.0, -1.5)
        );
        assert_eq!(a.values.get(Param::Master), 6.0);
        assert_eq!(b.values.get(Param::Gain), 10.0);
        assert_eq!(b.free, vec![Param::Input, Param::Treble]);
        // Circuit values start at the archetype's own.
        let chain = Chain::for_archetype(Archetype::BritishLead);
        assert_eq!(a.values.get(Param::Drive), chain.drive_db);
    }

    #[test]
    fn a_shared_value_cannot_be_a_knob() {
        let err = parse(
            "archetype lead\nfree gain\ncapture a a.wav",
            Path::new("."),
            |_| Some(Archetype::BritishLead),
            |_| Ok((probe::signal(), probe::RATE)),
        )
        .err()
        .unwrap();
        assert!(err.to_string().contains("per capture"), "{err}");
    }
}
