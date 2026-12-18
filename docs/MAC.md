# Provare Oxidize Amps in Reaper su Mac

Il plugin è un VST3 per Mac Intel e Apple Silicon. Non è firmato da Apple: il passo 3
serve a farlo accettare dal Mac. C'è anche un'app standalone: vedi in fondo.

## Installazione da una versione pubblicata

Il modo più semplice: scarica **Oxidize-Amps-macOS.zip** dal sito
(https://dbrambilla13.github.io/amp-sim/) o dalle release su GitHub, aprilo e fai doppio clic
su **Install Oxidize Amps.command**. Installa plugin e app già compilati, toglie la quarantena e
scarica i quattro IR: niente Rust, niente account. Se il Mac non lo apre, nel Terminale
scrivi `bash ` (con lo spazio), trascina dentro il file e premi Invio.

Per aggiornare all'ultima versione pubblicata, dal Terminale:

```sh
bash <(curl -fsSL https://raw.githubusercontent.com/dbrambilla13/amp-sim/main/packaging/macos/install.sh) --release
```

Le versioni pubblicate escono di tanto in tanto; per provare `main` o una PR prima, usa i
metodi qui sotto, che compilano sul Mac.

## Installazione senza GitHub (pacchetto)

Non serve un account GitHub: basta un pacchetto zip con il codice, per esempio
`amp-sim-e3eb59f.zip` (il numero è il commit). Te lo prepara Claude, o chi ha il
repository, con `bash packaging/macos/pack.sh`, e lo mette per esempio su Google Drive.

1. Scarica lo zip e aprilo: esce la cartella `amp-sim-…`.
2. Doppio clic su **Installa Oxidize Amps.command**. Si apre il Terminale e fa tutto: la
   prima volta installa Rust e gli strumenti di Xcode, poi compila plugin e app sul tuo
   Mac, li installa e scarica i quattro IR.
3. Se il Mac non lo apre («sviluppatore non identificato»): apri il Terminale, scrivi
   `bash ` (con lo spazio), trascina dentro il file **Installa Oxidize Amps.command** e premi
   Invio.

Per aggiornare: scarica il pacchetto nuovo e rifai il doppio clic. Le compilazioni
restano in `~/Library/Caches/amp-sim/target`, quindi le volte dopo si ricompila solo
quello che è cambiato. La cartella dei pacchetti vecchi si può cancellare.

Serve la connessione a internet: Rust, le librerie e gli IR si scaricano da indirizzi
pubblici, senza accesso.

## Installazione con lo script e GitHub

`packaging/macos/install.sh` installa o aggiorna in un colpo il plugin, l'app e i quattro IR
gratuiti. Compila plugin e app sul tuo Mac dal codice di `main`: la prima volta installa
Rust e gli strumenti di Xcode e ci mette qualche minuto, le volte dopo molto meno. Le
build su GitHub non si usano più di default, perché i minuti macOS di GitHub Actions
sono finiti e costano.

Se `gh` è già installato e hai già fatto l'accesso (dopo il primo giro), basta una riga
nel Terminale, senza scaricare niente:

```sh
bash <(gh api -H 'Accept: application/vnd.github.raw' repos/dbrambilla13/amp-sim/contents/packaging/macos/install.sh)
```

Per non doverla ricordare, aggiungila una volta come comando `ampsim-update`:

```sh
echo "alias ampsim-update=\"bash <(gh api -H 'Accept: application/vnd.github.raw' repos/dbrambilla13/amp-sim/contents/packaging/macos/install.sh)\"" >> ~/.zshrc
```

La prima volta, o senza `gh`:

1. Su GitHub apri `packaging/macos/install.sh` nel repository `amp-sim` e premi
   **Download raw file** (l'icona con la freccia in alto a destra del file).
2. Nel Terminale:

   ```sh
   bash ~/Downloads/install.sh
   ```

Il repository è privato, quindi lo script scarica tramite la GitHub CLI (`gh`): se manca
la installa con Homebrew (o ti dice dove scaricarla), e la prima volta ti fa accedere a
GitHub dal browser. Per aggiornare basta rilanciarlo. Altre opzioni:

- `--branch NOME` compila un branch, per esempio quello di una PR, così la senti prima
  del merge: `ampsim-update --branch claude/plexi-v2-bypass`. Per tornare a `main`
  rilancia senza opzioni.
- `--ci` scarica l'ultima build verde da GitHub Actions invece di compilare: serve che
  qualcuno abbia lanciato a mano il workflow **macOS VST3** (**Run workflow**) negli
  ultimi 30 giorni.
- `--no-app`, `--no-vst3` e `--no-irs` saltano una parte.

Se la prima volta si apre una finestra per gli strumenti da riga di comando di Xcode,
installali e rilancia lo script.

Senza script, i passi a mano sono questi (servono una build sulla pagina Actions).

## 1. Scarica il plugin

1. Su GitHub apri il repository `amp-sim`, scheda **Actions**, workflow **macOS VST3**.
2. Apri l'ultima esecuzione con la spunta verde sul branch `main`.
3. In fondo, in **Artifacts**, scarica **Oxidize-Amps-VST3-macOS**.
4. Apri lo zip scaricato e poi lo zip che contiene: esce la cartella `Oxidize Amps.vst3`.

## 2. Mettilo al suo posto

Nel Finder: menu **Vai › Vai alla cartella…**, scrivi `~/Library/Audio/Plug-Ins/VST3` e
trascina lì dentro `Oxidize Amps.vst3`.

## 3. Sbloccalo

Apri **Terminale** e incolla:

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/"Oxidize Amps.vst3"
```

Senza questo passo macOS lo blocca perché è scaricato da internet e non è firmato da Apple.

## 4. In Reaper

1. **Reaper › Settings › Plug-ins › VST**: premi **Re-scan**.
2. Crea una traccia, scegli l'ingresso della chitarra nella scheda audio e arma il
   monitoraggio (l'icona dell'altoparlante sulla traccia).
3. **FX** sulla traccia: aggiungi **VST3: Oxidize Amps (Oxidize Amps)**. Si apre la sua finestra:
   l'ingresso e lo stile in alto, poi un cursore per controllo, in fondo la cassa.
   Doppio clic su un cursore per riportarlo al default. Il pulsante **UI** di Reaper
   passa alla vista generica.
4. La cassa è nel plugin: scegli l'IR nel menu in fondo (vedi sotto). Se dopo il
   plugin usi una cassa vera, togli la spunta a **Cabinet**.
5. **Settings › Device**: un buffer da 64 o 128 campioni tiene bassa la latenza. Se
   senti click, passa a 128 o 256.

## IR delle casse

Senza cassa il suono è aspro. Il plugin e l'app leggono gli IR (file `.wav`) dalla
cartella **Musica › Oxidize Amps › IR** (`~/Music/Oxidize Amps/IR`), che creano da soli: il
pulsante **Folder** nella finestra la apre nel Finder. Mettici gli IR che vuoi, poi
premi **↻** e scegli il file nel menu. La scelta si salva col progetto; la prima volta
il plugin prende il primo file della cartella. Gli IR più lunghi di 0,5 s vengono
tagliati.

`install.sh` scarica quattro IR gratuiti, uno per stile (repository `fnpngn/IR`), con
nomi che dicono stile e cassa:

| Stile | IR | Cassa |
| --- | --- | --- |
| Top Boost 30 | `Chime - Vox AC30.wav` | Vox AC30 2x12 (DYNAX) |
| Blackface Twin | `Clean - Fender Twin Reverb.wav` | Fender Twin Reverb 2x12 (DYNAX) |
| Plexi 59 | `Crunch - Marshall 1960AHW.wav` | Marshall 1960AHW 4x12, Greenback (DYNAX) |
| Brit 800 | `Lead - 4x12 V30.wav` | 4x12 britannico con Vintage 30 (SMG) |
| Wreck Express | `Crunch - Marshall 1960AHW.wav` | la stessa del Crunch, finché non ne scegliamo una sua |
| Lead 6160 | `Lead - 4x12 V30.wav` | la stessa del Lead (4x12 con Vintage 30) |

Si spengono in pochi millisecondi e lasciano passare l'attacco delle note. Gli IR Allure
scaricati dalle versioni precedenti restano nella cartella: si possono cancellare.

La cassa del plugin non aggiunge latenza. Volendo si può ancora usare **ReaVerb** dopo il
plugin (con **Cabinet** spento): **Add › File**, solo **Wet**, **ZL** attivo.

## Livello d'ingresso

1. Premi **Auto** accanto a **Input** e, per i sei secondi del conto alla rovescia
   ("Play! 6 s"), suona forte come suoni di solito. Oxidize Amps regola Input perché le
   pennate più forti arrivino all'ampli a circa 1 V, come da una humbucker suonata forte.
   Se non arriva niente lo dice e Input non cambia.
2. A mano: Input a +12 dB vuol dire pennate forti a −12 dBFS sul meter della traccia.
   Se l'ampli satura poco alza Input; se rompe troppo presto, abbassalo.

Ogni stile ricorda le sue manopole e il suo Output: passando da uno stile all'altro
ritrovi le regolazioni di ciascuno. Output parte da 0 dB per tutti: a ore 12 gli stili
escono allo stesso volume.

Se cambi Gain, Master o cassa e il volume cambia molto, premi **Auto** accanto a
**Output** e suona per sei secondi come suonerai: Output si regola perché il suono arrivi
al volume comune a tutti gli stili (−18 LUFS). Agisce solo quando lo premi.

## Live

- **Livelli**: con tutte le manopole a ore 12 gli stili escono allo stesso volume,
  circa −18 LUFS. Alzando il Master il volume cresce come su un ampli vero: sul
  Clean fino a 20 dB. Usa **Output** (o il suo **Auto**) per rimettere a posto il livello, e tieni
  d'occhio il meter del master di Reaper (sopra 0 dBFS la scheda distorce).
- **CPU**: per blocco il plugin usa in media il 20–35% di un core di un computer recente
  (misura su Linux; un Mac Apple Silicon di solito è più veloce), con picchi entro il
  65%, a qualsiasi sample rate: a 88,2–96 kHz sovracampiona 2× invece di 4×.
- **Latenza**: il plugin non ne aggiunge (nessun lookahead).
- **Cambio di Style**: azzera il preamplificatore, quindi fa un piccolo stacco. Cambialo
  tra un pezzo e l'altro, non mentre suoni.
- **Stato salvato**: Reaper salva i controlli nel progetto. Per avere i tuoi suoni a
  portata salva dei preset dal menu **+** della finestra FX.

## Cosa c'è e cosa manca

- Style, Gain, Bass, Mid, Treble, Presence, Master, Input e Output funzionano. Il
  Master spinge il finale: dal Chime che rompe già a ore 12 al Clean, che resta pulito
  fino a circa 7.
- Speaker load (attivo di default) carica il finale con un altoparlante simulato: più
  bassi sulla risonanza e più acuti, soprattutto sul Chime. Spegnilo se dopo il plugin
  usi una cassa vera.
- L'interfaccia è semplice: l'ingresso, i tre stili, un cursore per controllo, la cassa.
- **Guitar on: Input 1 / Input 2** sceglie su quale dei due canali di una traccia
  stereo (o della scheda, nell'app) c'è la chitarra. L'ampli è mono: l'altro canale
  non si usa.
- Licenza: GPLv3, software libero (vedi `LICENSE`).

## App standalone

Per suonare senza Reaper: l'ampli e la cassa (vedi «IR delle casse») tra l'ingresso e
l'uscita della scheda audio, con la sua configurazione audio come le app dei simulatori
d'ampli. Lo script di installazione la installa insieme al plugin; a mano:

1. Su GitHub, scheda **Actions**, workflow **macOS VST3**, ultima esecuzione verde su
   `main`: scarica **Oxidize-Amps-App-macOS** e aprilo fino ad avere `Oxidize Amps.app`.
2. Trascinalo in **Applicazioni**, poi nel Terminale:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/Oxidize Amps.app"
   ```

3. Aprila. La prima volta macOS chiede l'accesso al microfono: consenti, altrimenti
   l'ingresso resta muto. Se l'hai negato: **Impostazioni di Sistema › Privacy e
   sicurezza › Microfono**.
4. Premi **Audio settings** in alto a destra (si apre da solo se l'audio non parte) e
   scegli:
   - **Input device** e **Output device**: la scheda audio (o *System default*, i
     dispositivi scelti in Impostazioni di Sistema › Suono);
   - **Guitar on**: l'ingresso della scheda a cui è collegata la chitarra. L'ampli è
     mono, gli altri ingressi non si usano;
   - **Outputs**: la coppia d'uscite su cui suonare (di solito 1–2);
   - **Sample rate**: *Device default* va bene;
   - **Buffer**: 128 campioni. Più basso = meno latenza e più CPU; se senti click,
     alzalo.

   Ogni cambio riapre l'audio subito. Tutto, controlli compresi, si salva e si riapre
   all'avvio.

In cima alla finestra la riga verde dice cosa è aperto (sample rate, buffer, latenza,
dispositivi e canali), o in rosso perché l'audio non parte. I misuratori **In** e **Out**
mostrano il segnale: se suonando **In** non si muove, l'ingresso scelto non è quello della
chitarra (o manca il permesso del microfono); se **In** si muove e non senti nulla,
controlla **Outputs** e il volume della scheda. **In** dovrebbe arrivare a circa −12 dB
sulle pennate forti: regola il gain della scheda.

