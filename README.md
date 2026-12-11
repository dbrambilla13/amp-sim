# Amp Sim

Amplificatore per chitarra simulato a partire dal circuito, in tempo reale, in
Rust. Tre stili: British Chime, American Clean, British Crunch. Il progetto e le
decisioni sono in [`docs/DESIGN.md`](docs/DESIGN.md).

> Stato: struttura pronta. Il modello applica solo il livello d'uscita; gli
> stadi arrivano uno alla volta (vedi il piano nel documento).

## Comandi

```sh
cargo test --workspace                       # test
cargo run -p amp-cli -- in.wav out.wav \
  --archetype crunch --gain 7 --master 6     # render offline (manopole 0–10)
cargo xtask bundle amp-plugin --release      # plugin CLAP in target/bundled/
cargo xtask bundle amp-plugin --release --features vst3   # anche VST3 (GPLv3)
```
