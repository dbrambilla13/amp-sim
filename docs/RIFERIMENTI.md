# Riferimenti per i modelli

Fonti esterne usate per controllare e migliorare il motore, con i valori che ne
abbiamo estratto. Le copie locali (PDF, pagine, codice di terzi) stanno in
`research/`, che è escluso da git: le licenze non ne permettono la
ridistribuzione. Questo file tiene i link e i numeri.

## Triodo 12AX7 (ECC83)

| Fonte | Cosa dà |
| --- | --- |
| Koren, [normankoren.com](https://www.normankoren.com/Audio/Tubemodspice_article.html) | Modello di placca usato da noi: mu 100, ex 1.4, kg1 1060, kp 600, kvb 300 |
| Giampiccolo et al., DAFx23 (`research/papers/g23.pdf`, da re.public.polimi.it) | Conferma i parametri Koren; tabella del modello Cardarilli |
| Macak, tesi (`research/papers/ccrma1.pdf`, da ccrma.stanford.edu) | Equazioni Koren, Dempwolf e Cohen; trasformatore Jiles-Atherton e Frohlich |
| AudioTK `DempwolfTriodeFunction` (`research/code/atk.h`) | Tre set Dempwolf misurati, sotto |
| LiveSPICE `Tubes.xml` ([github](https://github.com/dsharlet/LiveSPICE)) | Koren e Dempwolf per 12AX7, 12AT7, 12AU7, 12AY7; Koren per i pentodi |
| Yeh, tesi e TASLP 2010 ([ccrma](https://ccrma.stanford.edu/~dtyeh/papers/)) | Metodo K, modelli di stadio, analisi del clipping |

Dempwolf (`Ik = G·(ln(1+e^(C(Vpk/mu+Vgk)))/C)^gamma`, `Ig = Gg·(ln(1+e^(Cg·Vgk))/Cg)^xi + Ig0`):

| Set | G | mu | gamma | C | Gg | xi | Cg | Ig0 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.371e-3 | 83.9 | 1.349 | 4.56 | 3.263e-4 | 1.156 | 11.99 | 3.917e-8 |
| 2 | 2.242e-3 | 103.2 | 1.26 | 3.40 | 6.177e-4 | 1.314 | 9.901 | 8.025e-8 |
| 3 | 2.173e-3 | 100.2 | 1.28 | 3.19 | 5.911e-4 | 1.358 | 11.76 | 4.527e-8 |

Controlli fatti:

- La nostra corrente di griglia (gg 6.06e-4, cg 13.9, xi 1.354) coincide con i set 2 e 3: 0,24 mA a +0,5 V e 0,61 mA a +1 V.
- Koren sottostima la corrente a Vpk basso con Vgk ≈ 0 (0,27 mA contro 0,58 mA a 25 V). Interdizione Koren −4,4 V contro −3,8…−4,0 V misurati.
- Placca Dempwolf (set 3) nella catena: il 5150 resta uguale, il JCM800 peggiora (distanza 25,8 → 50,5). Scartata.
- Cardarilli nella catena: nessun miglioramento (5150 10,8 → 11,3).

Valve Wizard, *Designing Valve Preamps*, cap. 1 ([valvewizard.co.uk](https://valvewizard.co.uk/gainstage.html), `research/papers/vw_Common_Gain_Stage.pdf`):

- La corrente di griglia comincia verso Vgk = −1 V. Il datasheet dà −0,9 V per 0,3 µA.
- L'interdizione arriva oltre i −4 V teorici e in modo morbido ("island effect").
- Lo spostamento DC con il clipping cambia segno con il lato che clippa. Nel clipping in interdizione il catodo sale (−2,5 → 2,8 V). Nel clipping per corrente di griglia scende (1,0 → 0,9 V).
- La durezza del clipping di griglia cresce con la resistenza in serie alla griglia: uscita della placca precedente, partitore del volume, grid stopper.

Ampbooks, calcolatori ([ampbooks.com classic circuits](https://www.ampbooks.com/mobile/classic-circuits/)), verificati sul nostro `TriodeStage`:

| Stadio | Ampbooks | Nostro |
| --- | --- | --- |
| 12AX7, 100k, catodo bypassato: guadagno | 36 dB | 36,3 dB |
| Impedenza d'uscita | 38 kΩ | — |
| 275 V, 100k, 820 Ω: polarizzazione e placca | −1,0 V, 152 V | −0,93 V, 161 V |
| Cathode follower DC (JMP50): impedenza d'uscita | 615 Ω | — |
| LTP JMP50, coda 10k+5k, placche 82k/100k: guadagno | 28 dB | — |
| Bypass del catodo sul primo stadio JMP50 | quasi 7 dB di taglio dei bassi | — |

Valve Wizard, cathode follower DC ([dccf](https://valvewizard.co.uk/dccf.html)): a riposo la griglia assorbe corrente di continuo, circa 0,4 mA (fino a 0,8 mA in alcune varianti). Questa corrente comprime lo stadio che lo pilota.

## Pentodi di potenza

Koren, da LiveSPICE `Tubes.xml`, confrontati con i nostri:

| Valvola | mu | ex | kg1 | kp | kvb | Nota |
| --- | --- | --- | --- | --- | --- | --- |
| 6L6GC (nostro, Koren originale) | 8.7 | 1.35 | 1460 | 48 | 12 | |
| 6L6GC-JJ | 13.94 | 1.063 | 320.2 | 33.2 | 29.6 | da provare |
| EL84 (nostro) | 19.0 | 1.35 | 600 | 200 | 30 | |
| EL84-JJ | 19.56 | 1.35 | 593 | 131.34 | 17.5 | da provare |
| EL34-JJ | 11.55 | 1.35 | 650.2 | 51.85 | 25.4 | noi usiamo Ayumi |
| 6V6GTA | 10.7 | 1.31 | 1672 | 41.16 | 12.7 | |
| 6550 | 7.9 | 1.35 | 890 | 60 | 24 | |
| KT88-JJ | 12.43 | 1.218 | 315.7 | 26.72 | 36.1 | |

Ampbooks (JMP50): i tetrodi a fascio (6L6) hanno il ginocchio più netto dei pentodi (EL34). Con il carico reattivo dell'altoparlante la retta di carico diventa un'ellisse. Il ramo che scende passa nella zona sotto il ginocchio, dove le due valvole differiscono di più. Qui la corrente di schermo sale molto.

## Inverter di fase e finale

- Valve Wizard, LTP AC ([acltp](https://valvewizard.co.uk/acltp.html)): guadagno ≈ 30, cioè 15 per ogni placca. L'uscita invertente è circa il 6% più alta, a meno di ridurre la sua placca.
- [Aiken, LTP con la retta di carico](https://aikenamps.com/index.php/designing-long-tail-pairs-the-load-line-approach): blocking distortion con condensatori di accoppiamento grandi. Circa 22 nF come tetto pratico.
- Valve Wizard, [push-pull](https://valvewizard.co.uk/pp.html), [bias](https://valvewizard.co.uk/bias.html), [schermi e pentodi](https://valvewizard.co.uk/pentode.html), [alimentazione](https://valvewizard.co.uk/psu.html), [livellamento](https://valvewizard.co.uk/smoothing.html), [grid stopper](https://valvewizard.co.uk/gridstopper.html).
- Valve Wizard, *More Phase Inverters* (`research/papers/vw_More_Phase_Inverters.pdf`).

## Circuiti degli amplificatori

Pagine Ampbooks salvate in `research/pages/`:

- JMP50 1987
- AC30
- AC15
- Soldano SLO
- Peavey
- Vibroverb
- Bassman 5F6-A e il suo tone stack
- Power amp JCM800 2204
- Inverter Hiwatt
- Ripple in classe AB

Schemi del 2203 da [thetubestore.com](https://www.thetubestore.com/marshall-schematics) (non ancora scaricati).

## Pedali

- TS808: [ElectroSmash](https://electrosmash.com/posts/tube-screamer-analysis/), `research/pages/es_tube-screamer-analysis.txt`.
- Klon: [Coda Effects](https://www.coda-effects.com/p/klon-centaur-circuit-analysis.html), `research/pages/coda_klon.txt`. Analisi lineare MNA su [tiburonboy.github.io](https://tiburonboy.github.io/Symbolic-Modified-Nodal-Analysis-using-Python/).

## Altoparlanti e raddrizzatori

- Jensen C12N, scheda ufficiale (8 Ω): Re 6,05 Ω, fs 113 Hz, Qms 7,52. Qts 1,02 secondo i database.
- Per Celestion non abbiamo trovato i parametri Thiele-Small pubblicati. loudspeakerdatabase.com rifiuta i client automatici.
- 5U4: caduta di circa 50 V a 250 mA, più resistenza in serie della GZ34 ([diyaudio](https://diyaudio.com/community/threads/gz34-vs-5u4-vs-diodes.414280)). La GZ34 è la più rigida tra le raddrizzatrici a valvola.

## Dataset di ampli veri (DI + uscita)

| Dataset | Cosa c'è | Licenza | Note |
| --- | --- | --- | --- |
| Marshall JVM410H, canale OD1 (Miklánek, Wright, Välimäki, Schimmel, DAFx 2023), [Zenodo 7970723](https://zenodo.org/record/7970723) | DI di chitarra e basso con gain, bass, mid, treble e master variati | CC BY 4.0 | 4,4 GB; l'unico con le manopole variate |
| Liegi (Schmitz ed Embrechts, AES 2018/2019), nella raccolta [ToneTwist AFx](https://github.com/mcomunita/tonetwist-afx-dataset) | Mesa Mark V Clean ed Extreme, Mesa 5:50 Crunch, Engl Retro Tube 50 Drive, Blackstar HT5 Metal; su Zenodo solo Gain 5 (l'originale ha Gain 1–10) | CC BY-NC 4.0 | ~45 MB l'uno, 44,1 kHz float, ~2,5 min di DI; uscita diretta senza cassa, allineata a 1–3 campioni; le altre manopole non sono documentate |
| Nella stessa raccolta: Blackstar HT-1, Fender Blues Jr, Mesa Mark V Crunch, Mesa 5:50 Clean e Burn, Ibanez TSA15 | come sopra | varie | non ancora scaricati |

Scartati: Amp-Space / rockingface (chiuso, piccolo), GOAT (profili NAM), EGDB (plugin BIAS
FX), il Matchless DC-30 di Neural DSP (non pubblicato), i paper che usano solo plugin. Il
Peavey 6505 di DAFx 2023 (reamp con load box) non risulta pubblicato.

## Altri metodi studiati

- **Catture NAM** come riferimento realistico per il loop `score` (CALIBRATION.md, punto 5):
  scaricate da TONE3000, meglio se "calibrated" e con le manopole scritte.
- **Fractal**: un modello parametrico generico tarato su ampli veri (MIMIC: toni di prova,
  rumore, curve dei potenziometri misurate). Le lacune trovate per noi sono in DBR-235
  (compressione termica dell'altoparlante) e DBR-236 (diodi soppressori e ginocchio dei
  finali), oltre a tapers misurati e risonanza dei filtri di griglia schermo.
- **AX8 di Daniele**: solo per controllare la risposta delle manopole, non come verità
  (è una simulazione).
- **Un ampli vero registrato da noi** (Koch Twintone, Marshall 1987): DI e `probe.wav` in
  reamp, tono a 1 kHz per il livello, foto delle manopole, 4–5 impostazioni, uscita su
  carico senza emulazione di cassa.

## Da cercare ancora

- Paper su ADAA e anti-aliasing (hsu-hh.de DAFx2019, polimi DAFx2020).
- Holters e Zölzer, Jiles-Atherton (DAFx16).
- DDSP guitar amp (arXiv 2408.11405).
- Cohen e Hélie (HAL hal-00811215).
- Curve d'impedenza misurate di casse 1x12 e 4x12.

## Piano di prove e migliorie, in ordine di priorità

1. **DBR-202: impedenza della sorgente nella griglia.** Riguarda tutti gli ampli. La prova rapida migliora 5150, JCM800 e TW e sposta l'asimmetria verso i NAM.
2. **DBR-203: test di taratura** contro i valori di Ampbooks e Valve Wizard. Comprende il controllo della corrente di griglia del cathode follower.
3. **DBR-204: set Koren JJ** per 6L6GC ed EL84, sul Clean e sul Chime.
4. **DBR-193: Clean, Chime e Lead tarati sui NAM.** I fit sono in corso: 27,7 → 15,9, 49,5 → 15,7 e 32,8 → 11,5.
5. **DBR-177: interdizione morbida** (island effect). Koren taglia a −4,4 V, i dati reali vanno oltre −4 V con un ginocchio arrotondato.
6. **DBR-198: inverter con memoria.** Bias shift da corrente di griglia del finale e sbilanciamento del 6% tra le uscite.
7. **DBR-196: carico dell'altoparlante.** Usare i parametri Thiele-Small reali (C12N: Re 6,05 Ω, fs 113 Hz, Qms 7,5).
8. **DBR-205: sag per tipo di raddrizzatore.**
9. **DBR-180: anti-aliasing / ADAA**, quando avremo i paper.
10. **DBR-178: alimentazione RC del preamp.**
