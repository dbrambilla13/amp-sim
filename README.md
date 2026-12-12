# Amp Sim

Amplificatore per chitarra simulato a partire dal circuito, in tempo reale, in
Rust. Tre stili: British Chime, American Clean, British Crunch. Il progetto e le
decisioni sono in [`docs/DESIGN.md`](docs/DESIGN.md).

> Stato: il modello è completo per i tre archetipi (triodi 12AX7, cathode
> follower, tone stack, finale push-pull con controreazione e presence, sag
> dell'alimentazione e carico di altoparlante; le parti validate con ngspice).
> Plugin VST3 con finestra, pronto per il live in Reaper, e app standalone per Mac
> (vedi [`docs/MAC.md`](docs/MAC.md)). Resta la calibrazione all'ascolto con DI
> vere (vedi il piano nel documento).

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
cargo run --release -p amp-plugin --features standalone --bin amp-sim-app   # app standalone
cargo run --release -p amp-core --example realtime   # costo per blocco in tempo reale
```

`spice/` contiene le netlist ngspice usate per validare gli stadi.

Per provare il plugin in Reaper su Mac, o l'app standalone: [`docs/MAC.md`](docs/MAC.md). La
CI li compila e li verifica a ogni push su `main`; `packaging/macos/install.sh` li installa
(con gli IR) dall'ultima build verde.
