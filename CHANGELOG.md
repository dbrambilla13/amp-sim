# Changelog · Novità

Each published version has a section here, `## X.Y.Z`, equal to the version in `Cargo.toml`:
the **Release** workflow copies it into the release notes and refuses to run without it. Write
it for players, in English and then in Italian (`### English`, `### Italiano`).

Ogni versione pubblicata ha qui la sua sezione, `## X.Y.Z`, uguale alla versione in
`Cargo.toml`: il workflow **Release** la copia nelle note della release e non parte se manca.
Si scrive per chi suona, in inglese e poi in italiano.

## 0.3.0-beta.4

### English

Pre-release, with everything in 0.3.0-beta.3: the website still offers 0.2.0.

- **New amp names**, which recall the originals without the brands: British Chime is now
  **Top Boost 30**, American Clean **Blackface Twin**, British Crunch **Plexi 59**, British Lead
  **Brit 800**, Boutique Crunch **Wreck Express**, Modern High Gain **Lead 6160**, American Lead
  **Solo 100** and Boutique Lead **Little Box**. The old descriptive name stays under each amp.
  Saved projects and settings open as before.
- **Solo 100 and Little Box calibrated** against captures of the real amps: closer to the
  originals, with the same loudness as the other amps at noon.
- **Solo 100 runs in real time**: picking hard at 96 kHz with small buffers no longer causes
  dropouts and scratchy distortion. The sound is unchanged.

### Italiano

Pre-release, con tutto quello della 0.3.0-beta.3: il sito offre ancora la 0.2.0.

- **Nuovi nomi degli ampli**, che ricordano gli originali senza i marchi: British Chime diventa
  **Top Boost 30**, American Clean **Blackface Twin**, British Crunch **Plexi 59**, British Lead
  **Brit 800**, Boutique Crunch **Wreck Express**, Modern High Gain **Lead 6160**, American Lead
  **Solo 100** e Boutique Lead **Little Box**. Sotto ogni ampli resta il vecchio nome
  descrittivo. Progetti e impostazioni salvati si aprono come prima.
- **Solo 100 e Little Box tarati** su catture degli ampli veri: più vicini agli originali, con lo
  stesso volume degli altri ampli a ore 12.
- **Il Solo 100 regge il tempo reale**: suonando forte a 96 kHz con buffer piccoli non ci sono più
  interruzioni e distorsione graffiante. Il suono non cambia.

## 0.3.0-beta.3

### English

Pre-release, with everything in 0.3.0-beta.2: the website still offers 0.2.0.

- **Four overdrive pedals**: a menu under the pedal's name picks **Scream 808** (as before),
  **Super Drive**, **Gold Horse** or **Blue Pre**, each modelled from its circuit and matched in
  level to the Scream 808 with the knobs at noon. Every copy of the pedal has its own choice;
  projects and settings saved before open with the Scream 808.
- **User guide** on the website, in English and Italian: the block grid, each amp style and
  block, and the standalone app's settings.

### Italiano

Pre-release, con tutto quello della 0.3.0-beta.2: il sito offre ancora la 0.2.0.

- **Quattro pedali overdrive**: un menu sotto il nome del pedale sceglie **Scream 808** (come
  prima), **Super Drive**, **Gold Horse** o **Blue Pre**, ognuno modellato dal suo circuito e
  allineato in volume allo Scream 808 con le manopole a ore 12. Ogni copia del pedale ha la sua
  scelta; progetti e impostazioni salvati prima si aprono con lo Scream 808.
- **Guida utente** sul sito, in inglese e in italiano: la griglia dei blocchi, ogni stile di
  ampli e ogni blocco, le impostazioni dell'app standalone.

## 0.3.0-beta.2

### English

Pre-release, with everything in 0.3.0-beta.1: the website still offers 0.2.0.

- **Clean audio restart in the standalone app**: changing the audio interface settings (devices,
  sample rate, buffer size) or pressing **Restart audio** stops the streams and waits two seconds
  before reopening them, so CoreAudio and USB drivers can settle without clicks or artefacts.
  Several changes in a row restart only once, and the status bar says **Restarting audio…**.
- **Two new amps**: **American Lead**, inspired by the overdrive channel of a classic
  Californian high-gain head (four preamp stages with a cold clipper, four 6L6s), and
  **Boutique Lead**, inspired by a modern hot-rodded British 50 W (a tight, aggressive cascade,
  two EL34s). Both are modelled from their circuits.
- **More delays and reverbs**: up to 4 of each, each with its own settings. Reverbs go anywhere
  in the grid, branches included: the one at the end of the main row, after every branch has
  merged, is stereo; the others are mono, like a reverb pedal in front of the amp.
- **Module view**: the rest of the chain stays visible around the open block, blurred; click it
  to go back to the chain.
- **CPU meter** in the standalone app, next to IN and OUT: how much of each audio buffer's time
  the processing takes. It turns red from 80%, close to dropouts.
- **Equal loudness**: every amp with its knobs at noon now plays at the same volume on a real
  guitar DI, within 0.1 dB.

### Italiano

Pre-release, con tutto quello della 0.3.0-beta.1: il sito offre ancora la 0.2.0.

- **Riavvio audio pulito nell'app standalone**: cambiando le impostazioni della scheda audio
  (dispositivi, sample rate, dimensione del buffer) o premendo **Restart audio**, l'app ferma gli
  stream e aspetta due secondi prima di riaprirli, così CoreAudio e i driver USB si assestano
  senza click né artefatti. Più modifiche di fila fanno un solo riavvio, e la barra di stato dice
  **Restarting audio…**.
- **Due nuovi ampli**: **American Lead**, ispirato al canale overdrive di una classica testata
  californiana ad alto guadagno (quattro stadi di preamplificatore con un cold clipper, quattro
  6L6), e **Boutique Lead**, ispirato a un moderno 50 W britannico modificato (una cascata
  compatta e aggressiva, due EL34). Tutti e due sono modellati a partire dal circuito.
- **Più delay e riverberi**: fino a 4 per tipo, ognuno con le sue regolazioni. I riverberi vanno
  dove si vuole nella griglia, anche sui rami: quello in fondo alla riga principale, dopo che
  tutti i rami si sono uniti, è stereo; gli altri sono mono, come un pedale riverbero davanti
  all'ampli.
- **Vista modulo**: intorno al blocco aperto resta visibile il resto della catena, sfocato; un
  clic lì torna alla catena.
- **Meter CPU** nell'app standalone, accanto a IN e OUT: quanto del tempo di ogni buffer audio
  serve per il calcolo. Dall'80% diventa rosso, vicino alle interruzioni.
- **Stesso volume**: tutti gli ampli con le manopole a ore 12 ora suonano allo stesso volume su
  una vera DI di chitarra, entro 0,1 dB.

## 0.3.0-beta.1

### English

Pre-release, to try the new block grid: the website still offers 0.2.0.

- **Block grid**: the rack becomes a grid of blocks between an **In** and an **Out**. Drag a
  block to another cell, in any order; switch it off with its light (off is always a clean
  bypass, the amp too); click it to open its panel.
- **Parallel branches**: split the signal after any block into up to three branches that run
  side by side and merge before the Out, each with its own **level** and **pan** (stereo out).
  Add and remove columns and branches with **+** and **−**.
- **More copies**: up to 4 overdrives, 2 amps and 2 cabinets, each with its own settings and IR.
- **New blocks**: **Delay** (analog, tape, digital) and **Reverb** (spring, room, plate, hall).
- **In** has a **noise gate** and **Out** a **high-pass** and **low-pass** filter, all off by
  default.
- **New look**: one design system for plugin and app, flat meters, a square 4x12 cabinet, and an
  app icon (window, Mac app and Windows `.exe`).
- Projects and settings saved with 0.2.0 open as before.

### Italiano

Pre-release, per provare la nuova griglia di blocchi: il sito offre ancora la 0.2.0.

- **Griglia di blocchi**: il rack diventa una griglia di blocchi tra un **In** e un **Out**. Un
  blocco si trascina in un'altra cella, in qualsiasi ordine; la spia lo spegne (spento è sempre
  un bypass pulito, anche l'ampli); con un clic si apre il suo pannello.
- **Rami paralleli**: dopo qualunque blocco il segnale si divide in fino a tre rami che girano
  affiancati e si riuniscono prima dell'Out, ognuno con il suo **livello** e **pan** (uscita
  stereo). Colonne e rami si aggiungono e tolgono con **+** e **−**.
- **Più copie**: fino a 4 overdrive, 2 ampli e 2 casse, ognuno con le sue regolazioni e il suo IR.
- **Blocchi nuovi**: **Delay** (analogico, nastro, digitale) e **Riverbero** (molla, stanza,
  piastra, sala).
- **In** ha un **noise gate** e **Out** un filtro **passa-alto** e **passa-basso**, tutti spenti
  di default.
- **Look nuovo**: un solo design system per plugin e app, meter piatti, una cassa 4x12 quadrata
  e l'icona dell'app (finestra, app per Mac ed `.exe` per Windows).
- I progetti e le impostazioni salvati con la 0.2.0 si aprono come prima.

## 0.2.0

### English

- **Rack interface in the standalone app**: the app now shares the plugin's five-slot rack
  window (overdrive pedal, amp head and cabinet IR), with the chain overview, zoom-in module
  view and schematic faceplates matching the original panels.
- **All six styles in the standalone app**: added **Boutique Crunch** and **Modern High Gain**,
  plus rack layout persistence in `settings.json` (modules removed from the rack are bypassed).
- **Refined standalone layout**: top and bottom Input/Output bars with **Auto** calibration,
  `IN`/`OUT` meters, audio status bar and collapsible **Audio settings**.

### Italiano

- **Interfaccia a rack nell'app standalone**: l'app usa ora la stessa finestra a cinque slot del
  plugin (pedale overdrive, testata e cassa IR), con vista catena, zoom sul singolo modulo e
  pannelli schematici fedeli agli originali.
- **Tutti e sei gli stili nell'app standalone**: aggiunti **Boutique Crunch** e **Modern High
  Gain**, oltre al salvataggio della disposizione del rack in `settings.json` (i moduli tolti
  dal rack vengono esclusi).
- **Layout aggiornato per l'app**: barre superiore e inferiore con calibrazione **Auto** su Input
  e Output, misuratori `IN`/`OUT`, barra di stato dell'audio e pannello apribile **Audio
  settings**.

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
