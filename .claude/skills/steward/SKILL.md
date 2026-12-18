---
name: steward
description: How /ship and /steward watches work on amp-sim pull requests. Covers the checks to run before every push, how to fix a red CI at its cause, which project rules a fix must keep, who may merge, and what never to do (force-push, silence a test).
---

# Watching an amp-sim pull request

`AGENTS.md` and `docs/DESIGN.md` hold the project rules. This file only adds how a watch works.

## Before every push

Run these and push only when all pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p amp-plugin --features vst3 -- -D warnings
cargo test --workspace
```

When the change touches `amp-plugin/` or the manifests, also run `cargo xtask bundle amp-plugin --release`.

## Red CI

- CI uses the latest stable Rust, which can be newer than the local one. If a check fails in CI and passes locally, install CI's exact version (`rustup toolchain install <version> --profile minimal -c clippy`). Reproduce the failure with `cargo +<version> …`, then fix it.
- Fix the root cause. If a lint fires inside a dependency's macro, allow it on the narrowest item, with a comment naming the dependency and the rust-lang issue. Never allow it across the crate.
- Never skip, `#[ignore]` or loosen a test to get green. A DSP test whose tolerance looks wrong goes to the user with the measured numbers.

## What a fix must keep

- Nothing reached from `Amp::process` allocates, locks or blocks. Debug plugin builds enforce this with `assert_process_allocs`.
- `amp-core` never depends on plugin or audio-device crates.
- Plugin parameter ids (`#[id = …]`) never change.
- User-facing amp names evoke the original without the brand (table in `docs/DESIGN.md`); no maker names.
- A change that moves a decision (archetypes, controls, stages, licensing) updates `docs/DESIGN.md` in the same push.
- Cabinet IRs never enter git.

## Review comments

Do small, clear asks and reply on the thread. Take a design change to the user as a proposal; do not push it. That covers the model, the controls, the archetypes or the plugin formats.

## Merging

The owner lets Claude merge, on the two paths in `docs/AUTOMATION.md` only. One is the session that
opened the pull request; the other is the `Claude review` workflow's merge step. Both merge only
under the conditions there, squash, and delete the branch. A watch on a pull request that another
session opened, or that a person opened, never merges. Nobody enables auto-merge.

## Never
- Force-push, rebase or amend a branch that has commits from someone else.
- Push an empty commit, or close and reopen the PR to rerun CI.

## Language

Everything in the repository is in English: code, comments, commit messages, docs, the website and pull request descriptions and comments.
