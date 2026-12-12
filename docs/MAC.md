# Provare Amp Sim in Reaper su Mac

Il plugin è un VST3 per Mac Intel e Apple Silicon. Non è firmato da Apple: il passo 3
serve a farlo accettare dal Mac. C'è anche un'app standalone: vedi in fondo.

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
   lo stile in alto, poi un cursore per controllo. Doppio clic su un cursore per
   riportarlo al default. Il pulsante **UI** di Reaper passa alla vista generica.
4. Subito dopo aggiungi **ReaVerb** con l'IR della cassa (vedi sotto), oppure manda
   l'uscita a una cassa vera.
5. **Settings › Device**: un buffer da 64 o 128 campioni tiene bassa la latenza. Se
   senti click, passa a 128 o 256.

## IR delle casse

Senza cassa il suono è aspro. Tre IR gratuiti, uno per stile, si scaricano da GitHub
(repository `fnpngn/IR`, cartella `Allure Pack`), oppure con `irs/fetch.sh` dal Terminale:

| Stile | IR |
| --- | --- |
| British Chime | `Allure_64_A30_G12.wav` |
| American Clean | `Allure_64_USDeluxe_P12N.wav` |
| British Crunch | `Allure_67_Brit_Greenback.wav` |

In ReaVerb: **Add › File** e scegli il file `.wav`. Togli il segnale **Dry**
(solo **Wet**) e attiva **ZL** (zero latency), per non aggiungere latenza.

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
- L'interfaccia è semplice: i tre stili e un cursore per controllo.
- Licenza: i binding VST3 sono GPLv3. Per uso personale non cambia nulla; per distribuire
  il plugin a terzi va rispettata la GPLv3.

## App standalone

Per suonare senza Reaper: l'ampli tra l'ingresso e l'uscita della scheda audio, con la
stessa finestra del plugin. Non ha la cassa: dopo serve una cassa vera, oppure usa
Reaper con l'IR.

1. Su GitHub, scheda **Actions**, workflow **macOS VST3**, ultima esecuzione verde su
   `main`: scarica **Amp-Sim-App-macOS** e aprilo fino ad avere `Amp Sim.app`.
2. Trascinalo in **Applicazioni**, poi nel Terminale:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/Amp Sim.app"
   ```

3. In **Impostazioni di Sistema › Suono** scegli la scheda audio come ingresso e come
   uscita. L'app usa questi due dispositivi, al loro sample rate, con un buffer da 128
   campioni. La chitarra va nell'**ingresso 1**: l'ingresso 2 non viene usato, e il suono
   esce uguale su entrambe le uscite. Funziona con schede da 1 o 2 ingressi e altrettante
   uscite.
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

`--audio-layout 2` è per le schede con 2 ingressi e 2 uscite, `1` per 1 e 1. Con le opzioni
il sample rate va dato (`--sample-rate`), e deve essere quello impostato per la scheda.

`--help` mostra tutte le opzioni.

