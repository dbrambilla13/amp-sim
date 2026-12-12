# Provare Amp Sim in Reaper su Mac

Il plugin è un VST3 per Mac Intel e Apple Silicon. Non è firmato da Apple: il passo 3
serve a farlo accettare dal Mac.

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
3. **FX** sulla traccia: aggiungi **VST3: Amp Sim (amp-sim)**.
4. Subito dopo aggiungi **ReaVerb** con l'IR della cassa (vedi sotto), oppure manda
   l'uscita a una cassa vera.
5. **Settings › Device**: un buffer da 64 o 128 campioni tiene bassa la latenza.

## IR delle casse

Senza cassa il suono è aspro. Tre IR gratuiti, uno per stile, si scaricano da GitHub
(repository `fnpngn/IR`, cartella `Allure Pack`), oppure con `irs/fetch.sh` dal Terminale:

| Stile | IR |
| --- | --- |
| British Chime | `Allure_64_A30_G12.wav` |
| American Clean | `Allure_64_USDeluxe_P12N.wav` |
| British Crunch | `Allure_67_Brit_Greenback.wav` |

In ReaVerb: **Add › File** e scegli il file `.wav`. Togli il segnale **Dry**
(solo **Wet**).

## Livello d'ingresso

Il modello tratta un campione a 1,0 come 1 V all'ingresso dell'ampli. Molte schede audio
arrivano a fondo scala con 3–4 V, quindi l'ampli sente la chitarra più debole di un ampli
vero. Se satura poco anche con la pennata forte, metti prima di Amp Sim il plugin
**JS: Volume Adjustment** e alza di 6–10 dB.

## Cosa c'è e cosa manca

- Style, Gain, Bass, Mid, Treble, Presence, Master e Output funzionano. Il Master
  spinge il finale: a 7–10 satura anche quello.
- Speaker load (attivo di default) carica il finale con un altoparlante simulato: più
  bassi sulla risonanza e più acuti, soprattutto sul Chime. Spegnilo se dopo il plugin
  usi una cassa vera.
- Non c'è un'interfaccia grafica: Reaper mostra i controlli come cursori.
- Licenza: i binding VST3 sono GPLv3. Per uso personale non cambia nulla; per distribuire
  il plugin a terzi va rispettata la GPLv3.
