# IR per i test d'ascolto

Questa cartella è ignorata da git, tranne questo file e `fetch.sh`. Gli IR servono solo a
generare i WAV di prova con `amp-cli --cab`. Il plugin e l'app leggono gli IR da un'altra
cartella, `~/Music/Amp Sim/IR` (vedi `docs/MAC.md`).

```sh
irs/fetch.sh                                   # scarica i tre IR e ne verifica l'hash
cargo run -p amp-cli -- in.wav out.wav --archetype crunch --cab
```

| File | Archetipo | IR | Fonte | Licenza |
| --- | --- | --- | --- | --- |
| `chime.wav` | British Chime | `Allure_64_A30_G12`: 2x12 stile AC30, Celestion G12 | Line 6 Allure Pack (Dan Boul, 65 Amps) | download gratuito; ridistribuzione non concessa |
| `clean.wav` | American Clean | `Allure_64_USDeluxe_P12N`: Fender Deluxe, Jensen P12N | come sopra | come sopra |
| `crunch.wav` | British Crunch | `Allure_67_Brit_Greenback`: 4x12 Celestion Greenback | come sopra | come sopra |

Per American Clean è un Deluxe con un 12" Jensen, non un Twin 2x12: è l'IR gratuito più vicino
trovato. Mono, 48 kHz, 24 bit, circa 43 ms. Copia di riferimento:
https://github.com/fnpngn/IR (cartella `Allure Pack`).
