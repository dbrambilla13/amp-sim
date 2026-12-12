# Taratura contro un riferimento

Come confrontare un archetipo con un riferimento (un profilo NAM, un ampli vero ripreso da
una load box) e tararlo. Vale per il Crunch come per ogni modello nuovo. Profili NAM, DI e
registrazioni dell'ampli non entrano nel repository: restano sul disco di chi tara.

## 1. Il profilo artificiale

```sh
amp-cli probe probe.wav
```

`probe.wav` è un segnale di prova fisso a 48 kHz, circa 70 s (`amp-cli/src/probe.rs`):

| Parte | Cosa misura |
| --- | --- |
| Sweep a −80 dBFS, 30 Hz–16 kHz | risposta in frequenza a piccolo segnale |
| Toni a 82, 220, 880, 2640 Hz, da −72 a 0 dBFS a passi di 3 dB | compressione, 2ª e 3ª armonica a ogni livello |
| Pilota a 1 kHz con un colpo forte a 110 Hz | quanto e per quanto il pilota cala dopo una nota forte (blocking, bias shift) |
| Toni brevi su ogni banda a −24 dBFS | risposta in frequenza mentre l'ampli distorce |
| Due toni, 196 + 247 Hz, a tre livelli | intermodulazione: toni differenza e somma (accordi impastati o chiari) |
| Tre plettrate sintetiche (110 Hz con armoniche) a −24, −12, −6 dBFS | inviluppo: attacco e quanto il sustain viene schiacciato |
| Mi basso a −6 dBFS per 2,5 s | quanto cala il livello con il sag |

1,0 nel file è 1 V all'ingresso dell'ampli con Input a 0 dB: lo stesso riferimento del
plugin. Il riferimento va registrato a 48 kHz, senza normalizzare e senza tagliare
l'inizio (qualche campione di latenza non conta).

Con un NAM: `render <profilo.nam> probe.wav nam.wav` (lo strumento di NeuralAmpModelerCore;
legge solo WAV PCM semplici, che è il formato che scrive `amp-cli`).

Limiti di un NAM come riferimento: la rete vede solo qualche decina di millisecondi di
passato, quindi sag e recupero lungo non li conosce (il suo sag è sempre 0 dB). Quelle
righe vanno lette solo contro un ampli vero.

## 2. Il confronto

```sh
amp-cli render --archetype crunch --master 9 ... probe.wav nostro.wav
amp-cli compare nam.wav nostro.wav
```

Stampa le distanze per parte (in dB, medie dei valori assoluti) e le tabelle affiancate:
riferimento e nostro per ogni banda, livello, armonica, prodotto di intermodulazione,
istante. Il livello assoluto del riferimento è arbitrario: le misure sono relative (a 1 kHz,
alla fondamentale, al primo istante) e la curva di compressione perde il suo scarto medio.

Per trovare lo stadio responsabile di una differenza conviene poi un test temporaneo in
`amp-core` che legga l'uscita di ogni stadio con lo stesso segnale (così è stato trovato il
blocking di V2 del Crunch, vedi DESIGN.md).

## 3. La taratura automatica

```sh
amp-cli fit --archetype crunch \
  --di di/user.wav --reference nam-di.wav \
  --probe-reference nam.wav \
  --free gain,bass,mid,treble,presence,master,input,drive \
  --start gain=8 --start master=9
```

Muove i parametri liberi (manopole, Input e, con `drive` e `feedback`, anche valori del
circuito) con una ricerca per coordinate, in parallelo sui core. Il punteggio somma:

- sulla DI: timbro (12 bande), inviluppo in tre bande a 20 ms, fattore di cresta;
- sul profilo: la distanza di `compare` (`Distance::total`).

Alla fine stampa i valori come opzioni di `amp-cli render`; i valori di circuito vanno
copiati a mano in `amp-core/src/chain.rs`. `Amp::set_tuning` è il punto d'aggancio: prova
una `Chain` diversa senza ricompilare.

## Procedura per un modello nuovo

1. Scrivi il circuito in `chain.rs` con i valori dello schema.
2. Genera il profilo, fallo passare nel riferimento, confronta.
3. Correggi prima ciò che è topologia (uno stadio sbagliato, un carico mancante: le armoniche
   e la risposta lo dicono), poi tara con `fit` le manopole e la spinta del finale
   (`drive_db`). Tieni un margine: Master a 10 deve spingere più del riferimento.
4. Ascolta: i numeri scelgono la direzione, l'orecchio decide.
