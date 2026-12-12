# IR per i test d'ascolto

Questa cartella è ignorata da git, tranne questo file e `fetch.sh`. Gli IR servono solo a
generare i WAV di prova con `amp-cli --cab`. Il plugin e l'app leggono gli IR da un'altra
cartella, `~/Music/Amp Sim/IR` (vedi `docs/MAC.md`).

```sh
irs/fetch.sh                                   # scarica i quattro IR e ne verifica l'hash
cargo run -p amp-cli -- in.wav out.wav --archetype crunch --cab
```

| File | Archetipo | IR | Fonte | Licenza |
| --- | --- | --- | --- | --- |
| `chime.wav` | British Chime | `DY VX AC30C C`: Vox AC30, 2x12 | campioni gratuiti DYNAX (dynax-japan.com) | download gratuito; ridistribuzione non concessa |
| `clean.wav` | American Clean | `DY Fend Twin Rev A`: Fender Twin Reverb, 2x12 | come sopra | come sopra |
| `crunch.wav` | British Crunch | `DY Mars 412 1960AHW A`: Marshall 1960AHW, 4x12 Greenback | come sopra | come sopra |
| `lead.wav` | British Lead | `SMG_UK_V30 57_dc`: 4x12 britannico con Vintage 30, SM57 | SMG, download gratuito | come sopra |

Scelti perché si spengono in fretta: nei medi il 90% dell'energia arriva entro 2–4 ms. Gli
IR dell'Allure Pack usati prima avevano riflessioni (7,6 ms nel Crunch, un'eco di 17 ms nel
Chime) che spalmavano l'attacco delle note. Mono, 24 bit, 48 kHz (il Lead 96 kHz), 0,5 s.
Copia di riferimento: https://github.com/fnpngn/IR (cartelle `DYNAX` e `0Miscellaneous`).
