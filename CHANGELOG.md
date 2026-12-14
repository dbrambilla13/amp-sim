# Changelog · Novità

Each published version has a section here, `## X.Y.Z`, equal to the version in `Cargo.toml`:
the **Release** workflow copies it into the release notes and refuses to run without it. Write
it for players, in English and then in Italian (`### English`, `### Italiano`).

Ogni versione pubblicata ha qui la sua sezione, `## X.Y.Z`, uguale alla versione in
`Cargo.toml`: il workflow **Release** la copia nelle note della release e non parte se manca.
Si scrive per chi suona, in inglese e poi in italiano.

## 0.1.0

### English

First public version, for Mac (Intel and Apple Silicon) and Windows.

- **VST3 plugin** with its own window, for Reaper and other VST3 hosts, and a **standalone
  app** with its own audio settings (interface, guitar input, outputs, sample rate, buffer).
- Six styles modelled from the circuit: British Chime, American Clean, British Crunch,
  British Lead, Boutique Crunch and Modern High Gain. Tube preamp, tone stack, push-pull
  power amp with presence, power-supply sag and a simulated speaker load.
- Controls: Gain, Bass, Mid, Treble, Presence, Master, Input and Output. Each style remembers
  its own settings.
- **Auto** on Input and Output: sets the input level and brings every style to the same
  loudness.
- Cabinet from an IR of your choice (`.wav` files in **Music › Amp Sim › IR**), with no added
  latency.

### Italiano

Prima versione pubblica, per Mac (Intel e Apple Silicon) e Windows.

- **Plugin VST3** con finestra, per Reaper e gli altri host VST3, e **app standalone** con la
  sua configurazione audio (scheda, ingresso della chitarra, uscite, sample rate, buffer).
- Sei stili simulati a partire dal circuito: British Chime, American Clean, British Crunch,
  British Lead, Boutique Crunch e Modern High Gain. Preamplificatore a valvole, tone stack,
  finale push-pull con presence, sag dell'alimentazione e altoparlante simulato.
- Controlli: Gain, Bass, Mid, Treble, Presence, Master, Input e Output. Ogni stile ricorda le
  sue regolazioni.
- **Auto** su Input e Output: regola il livello d'ingresso e porta tutti gli stili allo stesso
  volume.
- Cassa con IR a scelta (file `.wav` nella cartella **Musica › Amp Sim › IR**), senza latenza
  aggiunta.
