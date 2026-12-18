# IRs for listening tests

This folder is ignored by git, except this file and `fetch.sh`. The IRs are only used to make
test WAVs with `amp-cli --cab`. The plugin and the app read IRs from another folder,
`~/Music/Oxidize Amps/IR` (see `docs/MAC.md`).

```sh
irs/fetch.sh                                   # downloads the four IRs and checks their hashes
cargo run -p amp-cli -- in.wav out.wav --archetype crunch --cab
```

| File | Archetype | IR | Source | Licence |
| --- | --- | --- | --- | --- |
| `chime.wav` | Top Boost 30 | `DY VX AC30C C`: Vox AC30, 2x12 | DYNAX free samples (dynax-japan.com) | free download; redistribution not granted |
| `clean.wav` | Blackface Twin | `DY Fend Twin Rev A`: Fender Twin Reverb, 2x12 | as above | as above |
| `crunch.wav` | Plexi 59 | `DY Mars 412 1960AHW A`: Marshall 1960AHW, 4x12 Greenback | as above | as above |
| `lead.wav` | Brit 800 | `SMG_UK_V30 57_dc`: British 4x12 with Vintage 30, SM57 | SMG, free download | as above |

Chosen because they die away fast: in the mids 90% of the energy arrives within 2–4 ms. The
Allure Pack IRs used before had reflections (7.6 ms in the Crunch, a 17 ms echo in the Chime)
that smeared the notes' attack. Mono, 24 bit, 48 kHz (the Lead 96 kHz), 0.5 s.
Reference copy: https://github.com/fnpngn/IR (folders `DYNAX` and `0Miscellaneous`).
