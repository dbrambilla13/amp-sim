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
| Quattro palm mute (Mi basso, decadimento 60 ms) a −18 e −6 dBFS | se il colpo resta corto e secco o si gonfia (sag, blocking veloce) |
| Accordo di Mi pieno, plettrata di 40 ms, a −18 e −6 dBFS | inviluppo di 1,5 s e timbro in terzi d'ottava di un accordo vero |

Le ultime due parti sono state aggiunte dopo: un riferimento registrato con il segnale più
corto si legge ancora, e quelle righe restano fuori dalla distanza. Conviene comunque
rigenerare i riferimenti con il segnale nuovo.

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

Muove i parametri liberi (manopole, Input e anche valori del circuito: `drive`, `feedback`,
`resonance`, `coil`, `taper` (curva del pot Gain), `mismatch` (seconda coppia di finali più
debole), `idle` (mA a riposo, bias fisso), `screen` (resistenza di griglia schermo, Ω),
`pi-leak` (grid leak dell'inverter, kΩ), `sag` (resistenza dell'alimentazione, Ω)) con una ricerca per coordinate, in parallelo sui core. Il punteggio somma:

- sulla DI: timbro (12 bande), inviluppo in tre bande a 20 ms, fattore di cresta;
- sul profilo: la distanza di `compare` (`Distance::total`).

Alla fine stampa i valori come opzioni di `amp-cli render`; i valori di circuito vanno
copiati a mano in `amp-core/src/chain.rs`. `Amp::set_tuning` è il punto d'aggancio: prova
una `Chain` diversa senza ricompilare.

## 4. Più catture insieme

Un valore di circuito tarato su una sola cattura può solo spostare il problema sulle altre.
`fit-set` tara un archetipo su tutte le catture dello stesso ampli insieme: i valori di
circuito sono condivisi, manopole e Input sono di ogni cattura.

```sh
amp-cli fit-set jcm.set --rounds 60
```

```text
# JCM800 2203 a tre posizioni del Gain
archetype lead
speaker-load off
free drive mismatch
capture g1  jcm1.probe.wav  gain=1  master=6 input=-1.5 free=input
capture g5  jcm5.probe.wav  gain=5  master=6 input=-1.5 free=input
capture g10 jcm10.probe.wav gain=10 master=6 input=-1.5 free=input
```

`free` da solo elenca i valori di circuito condivisi; `free=` su una cattura quello che
muove solo lei (l'Input, una manopola di cui non si conosce la posizione). I percorsi sono
relativi al manifesto. Il punteggio è la distanza peggiore più 0,3 volte la media: non si
compra una media migliore sacrificando una cattura. La ricerca gira a 2× (veloce, stessa
distanza), poi rimisura tutto a 4×. Stampa le distanze e, per ogni cattura, le opzioni di
`render` con i valori di circuito cambiati.

Con una riga `di <chitarra.wav>` e `di-ref=<render del riferimento>` su ogni cattura conta
anche la DI (timbro, inviluppi, fattore di cresta, con gli stessi pesi di `fit`).

## 5. Il loop di validazione

Prima e dopo ogni modifica al modello: un punteggio per ogni ampli contro tutte le sue
catture NAM, senza ascoltare tutto.

```sh
amp-cli score sets/*.set --save base.tsv          # prima della modifica
amp-cli score sets/*.set --baseline base.tsv      # dopo
```

Ogni manifesto di `fit-set` è un ampli (il nome del file); `score` non tara niente, misura
ogni cattura con le sue manopole e il suo Input a 4× (probe più DI) e stampa la distanza di
ognuna, la media per ampli e, con `--baseline`, la variazione. La riga `overall` è la media
sugli ampli di ±√(variazione %) di ognuno, con i peggioramenti contati due volte: un
miglioramento su tutti gli ampli vale più dello stesso guadagno su uno solo, e una modifica
che ne peggiora uno paga caro. Negativo è meglio.

L'Input di ogni cattura (il livello a cui è stata fatta, di solito non scritto) si tara una
volta sola con `fit-set` e `free=input` sul modello di partenza, poi resta fisso nei
manifesti: ritararlo a ogni modifica nasconderebbe i peggioramenti.

Ultimo passo, dopo ogni modifica: `amp-cli level DI.wav` (la DI di Daniele, quella intera)
controlla che tutti gli ampli con le manopole a 5 suonino allo stesso volume, entro 0,5 dB
da −27 LUFS (vedi DESIGN.md, «Impostazioni per stile»). Se fallisce, stampa quanti dB
aggiungere a `level_db` di ogni archetipo in `chain.rs`.

Una cattura **calibrata** (nei metadati del `.nam`, `input_level_dbu`) dice l'Input: 0 dBFS
è un seno di quel livello (valore efficace), quindi Input =
`20·log10(0,775 · 10^(dBu/20) · √2)` dB (18,18 dBu → +18,93 dB). Lì si lascia libero il gain se
non è noto, e l'Input resta fisso.

Dicembre 2026, American Lead e Boutique Lead (`americanlead.set`, `boutiquelead.set`): due
catture calibrate di uno SLO-100 (gain stimato 5,25 e 5,5) e cinque del canale 2 di uno Small
Box (Gain 2–10, Input stimato). Con `free drive feedback idle sag` tutti e due vogliono più
controreazione, 22 dB (dallo schema 14 e 8); il resto quasi non conta. Punteggio 22,5 → 21,2
e 27,2 → 23,8; `level_db` riallineato.

Le catture, i loro render, la DI e i manifesti stanno nei file del progetto (`nam/`), fuori
dal repository. Insieme ai numeri conviene sempre qualche render da ascoltare.

## 6. Ampli veri da dataset pubblici

Un NAM è già un modello; un ampli vero registrato con la stessa DI all'ingresso e
all'uscita è la verità. Dal 2026-12 usiamo anche questi, con lo stesso metodo di Fractal: i
nostri moduli (triodi, griglia, finale, sag) configurati sul circuito dell'ampli del dataset
devono avvicinarsi all'originale. Le correzioni fatte nei moduli condivisi valgono per tutti
gli archetipi, quindi ogni modifica passa anche dal punto 5 (`score`) e da `amp-cli level`.

1. Controlla il dataset prima di usarlo: DI e uscita allineate (correlazione, pochi campioni
   di latenza), niente clipping, uscita diretta o con cassa (sopra i 5 kHz una cassa taglia
   30–40 dB rispetto ai medi), manopole documentate.
2. Scrivi il circuito con i valori dello schema e confronta l'uscita del nostro ampli senza IR
   (`--no-speaker-load` o no, secondo dove il dataset prende il segnale) con quella vera.
3. Misura: timbro in bande, inviluppi, fattore di cresta, armoniche; dove il dataset varia le
   manopole, di quanto cambia il suono reale contro il nostro (risposta delle manopole).
4. Per l'ascolto: un file che alterna ogni 5 s originale e nostro sullo stesso passaggio, con
   la stessa IR sopra (di solito la 4x12 del Crunch) e il volume pareggiato.

Primo caso, il JVM410H OD1 (dicembre 2026). `Chain::JVM_OD1` è il canale con i valori dello
schema (modo orange), solo per i confronti: `amp-cli render --archetype lead --circuit jvm-od1`.
Il dataset ha la stessa DI per ogni impostazione e i livelli assoluti, quindi misura anche
la risposta delle manopole. Risultati con Input −12 dB, Master 5 e `--no-speaker-load`:

- l'uscita del dataset è su un carico resistivo: con il nostro altoparlante simulato gli acuti
  venivano 3–6 dB in più;
- su 26 impostazioni il timbro sta in media entro 0,7–1,2 dB e il volume entro ±1 dB al variare
  di Gain, Bass, Mid e Treble, senza nessuna taratura del circuito;
- restano: 2 dB di bassi in meno a 100–200 Hz (il vero ha il Resonance nel finale: +3 dB a
  80 Hz tra uscita del preamp e altoparlante), acuti in più a gain alto e in meno a gain 1,
  tone stack tutto a 0 quasi muto (i pot veri hanno circa l'1% di resistenza residua: data a
  tutti peggiorava lo score NAM dell'1,8, scartata);
- un cutoff più morbido del 12AX7 (`kp` 450 o 300 invece di 600) non migliora.

Secondo giro, con Input −3 dB:

- il dataset è registrato in modo orange, non red: il condensatore da 1 µF manda a massa metà
  del carico di placca di V7b (22k invece di 104k). Con lui l'errore d'inviluppo, cioè la
  dinamica dell'attacco, si dimezza (da 1,3 a 0,65);
- `PowerValues::resonance` toglie una parte della controreazione sotto una frequenza, come il
  Resonance del finale vero; 0,5 a 150 Hz va meglio (il valore sul pannello non è noto). Per
  gli stili esistenti vale 0: lo score NAM non cambia (+0,00);
- su 25 impostazioni il timbro sta in media entro 0,75 dB (prima 0,96) e il volume entro
  ±0,6 dB;
- restano: 1,5–2,5 dB in meno a 125–200 Hz; da 8 a 12,8 kHz 2–4 dB in più a gain da 5 in su
  (non è aliasing: a 8x è uguale; più probabile la forma del cutoff del 12AX7, passo DBR-177);
  il nostro è meno dinamico sui picchi (crest 1–2 dB in meno).

I dataset, le fonti e le licenze sono in RIFERIMENTI.md. I file restano nei file del
progetto (`datasets/`), fuori dal repository.

## Procedura per un modello nuovo

1. Scrivi il circuito in `chain.rs` con i valori dello schema.
2. Genera il profilo, fallo passare nel riferimento, confronta.
3. Correggi prima ciò che è topologia (uno stadio sbagliato, un carico mancante: le armoniche
   e la risposta lo dicono), poi tara con `fit` le manopole e la spinta del finale
   (`drive_db`). Tieni un margine: Master a 10 deve spingere più del riferimento.
4. Ascolta: i numeri scelgono la direzione, l'orecchio decide.
