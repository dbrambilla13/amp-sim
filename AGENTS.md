# Amp Sim

Circuit-modeled guitar amplifier in Rust. Read `docs/DESIGN.md` before changing the model: it
holds the decisions (three archetypes, shared controls, touch feel first, simulated speaker load,
no cabinet or reverb) and the build order. Update it in the same change when a decision moves.

Write code in Ponytail mode: follow `docs/PONYTAIL.md` (the smallest complete change). The rules
below win where they differ. Its skills (`/ponytail`, `/ponytail-review`, `/ponytail-audit`, …) are
in `.claude/skills/ponytail*`.

- `amp-core` holds all the sound. It must not depend on plugin or audio-device crates.
- Nothing reached from `Amp::process` allocates, locks or blocks. Size buffers in `new` /
  `set_sample_rate`; smooth every control.
- User-facing names are British Chime / American Clean / British Crunch. Vox, Fender and Marshall
  are trademarks: reference circuits only, in comments and docs.
- Plugin parameter ids (`#[id = …]`) are saved in hosts' projects: never rename them.
- Cabinet IRs never enter git (`irs/` is ignored); note source and licence in `irs/README.md`.
- Docs for the musician are in Italian; code, comments and commit messages in English.
  Public material (the website, release packages' readmes, `CHANGELOG.md`) is in English and
  Italian.
- Releases are numbered and published only by the Release workflow, never on merge; see
  "Rilasci e sito" in `docs/DESIGN.md`. Raising `version` needs its `CHANGELOG.md` section.

Pull requests: the session that opens one follows it to green CI, then reviews, fixes, squash-merges
and deletes the branch under the rules in `docs/AUTOMATION.md`.

Checks before every push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. CI runs the same on every PR.
