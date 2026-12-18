# Oxidize Amps

Circuit-modeled guitar amplifier in Rust. Read `docs/DESIGN.md` before changing the model: it
holds the decisions (three archetypes, shared controls, touch feel first, simulated speaker load,
cabinet as a user-chosen IR) and the build order. Update it in the same change when a decision moves.

- `amp-core` holds all the sound. It must not depend on plugin or audio-device crates.
- Nothing reached from `Amp::process` allocates, locks or blocks. Size buffers in `new` /
  `set_sample_rate`; smooth every control.
- User-facing amp names evoke the original's nickname or model number without the brand (Plexi 59,
  Top Boost 30…; table in `docs/DESIGN.md`). Vox, Fender, Marshall and the other makers are
  trademarks: reference circuits only, in comments and docs.
- Plugin parameter ids (`#[id = …]`) are saved in hosts' projects: never rename them.
- Cabinet IRs never enter git (`irs/` is ignored); note source and licence in `irs/README.md`.
- Everything in the repository is in English: code, comments, identifiers, tests, docs, the
  website, release packages' readmes, `CHANGELOG.md`, script messages, commit messages and pull
  requests. No translations: the project is international.
- `site/guide.html` is the musician's guide (no amp brand names): a change a player can see or
  hear (a block, a control, an amp style) updates it in the same PR.
- Releases are numbered and published only by the Release workflow, never on merge; see
  "Releases and website" in `docs/DESIGN.md`. Raising `version` needs its `CHANGELOG.md` section.

Pull requests: the session that opens one follows it to green CI, then reviews, fixes, squash-merges
and deletes the branch under the rules in `docs/AUTOMATION.md`.

Checks before every push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. CI runs the same on every PR.
