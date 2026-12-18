# Oxidize Amps

Amplificatore per chitarra simulato a partire dal circuito, in tempo reale, in
Rust. Otto stili: Top Boost 30, Blackface Twin, Plexi 59, Brit 800, Wreck Express, Lead 6160, Solo 100, Little Box. Il progetto e le
decisioni sono in [`docs/DESIGN.md`](docs/DESIGN.md). Come confrontare e tarare un modello con un profilo NAM o un ampli vero: [`docs/CALIBRATION.md`](docs/CALIBRATION.md).

> Stato: il modello è completo per i quattro archetipi (triodi 12AX7, cathode
> follower, tone stack, finale push-pull con controreazione e presence, sag
> dell'alimentazione e carico di altoparlante; le parti validate con ngspice).
> Plugin VST3 con finestra, pronto per il live in Reaper, e app standalone per Mac e Windows
> (vedi [`docs/MAC.md`](docs/MAC.md)). Resta la calibrazione all'ascolto con DI
> vere (vedi il piano nel documento).

## Comandi

```sh
cargo test --workspace                       # test
cargo run -p amp-cli -- render in.wav out.wav \
  --archetype crunch --gain 7 --master 6     # render offline (manopole 0–10)
irs/fetch.sh                                 # scarica gli IR delle quattro casse
di/fetch.sh                                  # scarica due DI di chitarra vera
cargo run -p amp-cli -- synth strat.wav --pickup single     # DI sintetica
cargo run -p amp-cli -- render di/wright-a.wav out.wav --start 35 --end 58 \
  --archetype crunch --cab --normalize -20   # con la cassa, a volume d'ascolto
cargo xtask bundle amp-plugin --release --features vst3   # plugin VST3 (GPLv3) in target/bundled/
cargo run --release -p amp-app                # app standalone
cargo run -p amp-ui-egui --example preview    # la catena del plugin, senza host
cargo run -p amp-plugin --features standalone --example window -- --backend dummy  # la finestra vera del plugin
cargo run --release -p amp-core --example realtime   # costo per blocco in tempo reale
```

`spice/` contiene le netlist ngspice usate per validare gli stadi.

**Scarica** plugin e app per Mac e Windows dal sito, https://dbrambilla13.github.io/amp-sim/,
o dalle [release](https://github.com/dbrambilla13/amp-sim/releases). Novità: [`CHANGELOG.md`](CHANGELOG.md).
Come si pubblica una versione: «Rilasci e sito» in [`docs/DESIGN.md`](docs/DESIGN.md).
Licenza: [GPLv3](LICENSE).

Per provare il plugin in Reaper su Mac, o l'app standalone: [`docs/MAC.md`](docs/MAC.md). `packaging/macos/install.sh` li compila sul Mac
e li installa con gli IR; `packaging/macos/pack.sh` ne fa un pacchetto zip da installare senza GitHub; il workflow macOS della CI, che li verifica, gira solo a mano.

## Contributi / Contributions

Il progetto ha un solo autore e non accetta pull request esterne: le PR sono riservate ai
collaboratori. Segnalazioni di bug e richieste sono benvenute nelle
[issue](https://github.com/dbrambilla13/amp-sim/issues).

This project has a single author and does not accept external pull requests: pull requests are
limited to collaborators. Bug reports and requests are welcome as
[issues](https://github.com/dbrambilla13/amp-sim/issues).
