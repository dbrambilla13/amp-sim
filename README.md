# Amp Sim

Amplificatore per chitarra simulato a partire dal circuito, in tempo reale, in
Rust. Tre stili: British Chime, American Clean, British Crunch. Il progetto e le
decisioni sono in [`docs/DESIGN.md`](docs/DESIGN.md).

> Stato: il modello è completo per i tre archetipi (triodi 12AX7, cathode
> follower, tone stack, finale push-pull con controreazione e presence, sag
> dell'alimentazione e carico di altoparlante; le parti validate con ngspice).
> Pronto per il live in Reaper (vedi [`docs/MAC.md`](docs/MAC.md)). Prossimo
> passo: la calibrazione all'ascolto (vedi il piano nel documento).

## Comandi

```sh
cargo test --workspace                       # test
cargo run -p amp-cli -- render in.wav out.wav \
  --archetype crunch --gain 7 --master 6     # render offline (manopole 0–10)
irs/fetch.sh                                 # scarica gli IR delle tre casse
di/fetch.sh                                  # scarica due DI di chitarra vera
cargo run -p amp-cli -- synth strat.wav --pickup single     # DI sintetica
cargo run -p amp-cli -- render di/wright-a.wav out.wav --start 35 --end 58 \
  --archetype crunch --cab --normalize -20   # con la cassa, a volume d'ascolto
cargo xtask bundle amp-plugin --release --features vst3   # plugin VST3 (GPLv3) in target/bundled/
```

`spice/` contiene le netlist ngspice usate per validare gli stadi.

Per provare il plugin in Reaper su Mac: [`docs/MAC.md`](docs/MAC.md). La CI lo compila e lo
valida a ogni push su `main`.
