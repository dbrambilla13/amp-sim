# Provare Amp Sim in Reaper su Mac

Il plugin è un VST3 per Mac Intel e Apple Silicon. Non è firmato da Apple: il passo 3
serve a farlo accettare dal Mac. C'è anche un'app standalone: vedi in fondo.

## Installazione con lo script (consigliata)

`packaging/macos/install.sh` installa o aggiorna in un colpo il plugin, l'app e i tre IR
gratuiti, prendendo l'ultima build verde di `main`, e toglie la quarantena da solo.

1. Su GitHub apri `packaging/macos/install.sh` nel repository `amp-sim` e premi
   **Download raw file** (l'icona con la freccia in alto a destra del file).
2. Nel Terminale:

   ```sh
   bash ~/Downloads/install.sh
   ```

Il repository è privato, quindi lo script scarica tramite la GitHub CLI (`gh`): se manca
la installa con Homebrew (o ti dice dove scaricarla), e la prima volta ti fa accedere a
GitHub dal browser. Per aggiornare basta rilanciarlo. `--no-app`, `--no-vst3` e
`--no-irs` saltano una parte. Le build restano scaricabili 30 giorni: se l'ultima è più
vecchia, su GitHub rilancia il workflow **macOS VST3** (**Run workflow**) e riprova.

Senza script, i passi a mano sono questi.

## 1. Scarica il plugin

1. Su GitHub apri il repository `amp-sim`, scheda **Actions**, workflow **macOS VST3**.
2. Apri l'ultima esecuzione con la spunta verde sul branch `main`.
3. In fondo, in **Artifacts**, scarica **Amp-Sim-VST3-macOS**.
4. Apri lo zip scaricato e poi lo zip che contiene: esce la cartella `Amp Sim.vst3`.

## 2. Mettilo al suo posto

Nel Finder: menu **Vai › Vai alla cartella…**, scrivi `~/Library/Audio/Plug-Ins/VST3` e
trascina lì dentro `Amp Sim.vst3`.

## 3. Sbloccalo

Apri **Terminale** e incolla:

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/"Amp Sim.vst3"
```

Senza questo passo macOS lo blocca perché è scaricato da internet e non è firmato da Apple.

## 4. In Reaper

1. **Reaper › Settings › Plug-ins › VST**: premi **Re-scan**.
2. Crea una traccia, scegli l'ingresso della chitarra nella scheda audio e arma il
   monitoraggio (l'icona dell'altoparlante sulla traccia).
3. **FX** sulla traccia: aggiungi **VST3: Amp Sim (amp-sim)**. Si apre la sua finestra:
   l'ingresso e lo stile in alto, poi un cursore per controllo, in fondo la cassa.
   Doppio clic su un cursore per riportarlo al default. Il pulsante **UI** di Reaper
   passa alla vista generica.
4. La cassa è nel plugin: scegli l'IR nel menu in fondo (vedi sotto). Se dopo il
   plugin usi una cassa vera, togli la spunta a **Cabinet**.
5. **Settings › Device**: un buffer da 64 o 128 campioni tiene bassa la latenza. Se
   senti click, passa a 128 o 256.

## IR delle casse

Senza cassa il suono è aspro. Il plugin e l'app leggono gli IR (file `.wav`) dalla
cartella **Musica › Amp Sim › IR** (`~/Music/Amp Sim/IR`), che creano da soli: il
pulsante **Folder** nella finestra la apre nel Finder. Mettici gli IR che vuoi, poi
premi **↻** e scegli il file nel menu. La scelta si salva col progetto; la prima volta
il plugin prende il primo file della cartella. Gli IR più lunghi di 0,5 s vengono
tagliati.

Tre IR gratuiti, uno per stile (repository `fnpngn/IR`, cartella `Allure Pack`), si
scaricano nella cartella giusta incollando questo nel Terminale:

```sh
d="$HOME/Music/Amp Sim/IR"; mkdir -p "$d"; cd "$d"
base="https://media.githubusercontent.com/media/fnpngn/IR/master/Allure%20Pack"
for f in Allure_64_A30_G12 Allure_64_USDeluxe_P12N Allure_67_Brit_Greenback; do
  curl -fLO "$base/$f.wav"
done
```

| Stile | IR |
| --- | --- |
| British Chime | `Allure_64_A30_G12.wav` |
| American Clean | `Allure_64_USDeluxe_P12N.wav` |
| British Crunch | `Allure_67_Brit_Greenback.wav` |

La cassa del plugin non aggiunge latenza. Volendo si può ancora usare **ReaVerb** dopo il
plugin (con **Cabinet** spento): **Add › File**, solo **Wet**, **ZL** attivo.

## Livello d'ingresso

1. Con Amp Sim spento (bypass), regola il **gain della scheda audio** perché le pennate
   più forti arrivino a circa **−12 dBFS** sul meter della traccia.
2. Lascia **Input** di Amp Sim a **+12 dB** (default): così l'ampli riceve circa 1 V,
   come da una chitarra vera.
3. Se l'ampli satura poco anche con la pennata forte, alza Input di qualche dB; se rompe
   troppo presto, abbassalo.

## Live

- **Livelli**: con tutte le manopole a ore 12 i tre stili escono a un volume simile,
  circa −20 dBFS RMS. Alzando il Master il volume cresce come su un ampli vero: sul
  Clean fino a 20 dB. Usa **Output** per rimettere a posto il livello, e tieni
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
- Licenza: i binding VST3 sono GPLv3. Per uso personale non cambia nulla; per distribuire
  il plugin a terzi va rispettata la GPLv3.

## App standalone

Per suonare senza Reaper: l'ampli tra l'ingresso e l'uscita della scheda audio, con la
stessa finestra del plugin e la stessa cassa (vedi «IR delle casse»).

1. Su GitHub, scheda **Actions**, workflow **macOS VST3**, ultima esecuzione verde su
   `main`: scarica **Amp-Sim-App-macOS** e aprilo fino ad avere `Amp Sim.app`.
2. Trascinalo in **Applicazioni**, poi nel Terminale:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/Amp Sim.app"
   ```

3. In **Impostazioni di Sistema › Suono** scegli la scheda audio come ingresso e come
   uscita. L'app usa questi due dispositivi, al loro sample rate, con un buffer da 128
   campioni. Collega la chitarra a uno dei due ingressi e sceglilo nella finestra con
   **Guitar on: Input 1 / Input 2**; l'altro non si usa. Il suono esce uguale su
   entrambe le uscite. Funziona con 1 ingresso e 1 o 2 uscite, o con 2 ingressi e 2 uscite.
   All'avvio dal Terminale la prima riga dice quali dispositivi e quanti canali ha visto.
4. Aprila. La prima volta macOS chiede l'accesso al microfono: consenti, altrimenti
   l'ingresso resta muto. Se l'hai negato: **Impostazioni di Sistema › Privacy e
   sicurezza › Microfono**.

Se la finestra si apre ma non si sente nulla, avviala dal Terminale (comando qui sotto
senza opzioni) e guarda i messaggi: «Falling back to the dummy audio backend» vuol dire che
la scheda non si è aperta, e la riga prima dice perché.

```sh
"/Applications/Amp Sim.app/Contents/MacOS/amp-sim-app"
```

Per scegliere altri dispositivi o un altro buffer, dal Terminale:

```sh
"/Applications/Amp Sim.app/Contents/MacOS/amp-sim-app" --input-device "" # elenca gli ingressi
"/Applications/Amp Sim.app/Contents/MacOS/amp-sim-app" \
  --input-device "Nome scheda" --output-device "Nome scheda" --audio-layout 2 \
  --sample-rate 48000 --period-size 64
```

`--audio-layout 2` è per 2 ingressi e 2 uscite, `1` per 1 e 1, `3` per 1 ingresso e 2
uscite. Con le opzioni
il sample rate va dato (`--sample-rate`), e deve essere quello impostato per la scheda.

`--help` mostra tutte le opzioni.

