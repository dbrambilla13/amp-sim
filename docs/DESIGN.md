# Oxidize Amps: documento di progetto

Il nome del progetto è **Oxidize Amps** (prima «Amp Sim»): ossidare, arrugginire, richiama
Rust. Gli id del plugin (VST3, CLAP, bundle id dell'app) e la cartella delle impostazioni restano
quelli di «Amp Sim», così progetti e impostazioni salvati si riaprono.

Un amplificatore per chitarra **idealizzato**, simulato a partire dal circuito, che
elabora l'audio in tempo reale. Scritto in Rust.

## Obiettivo

1. **La sensazione al tocco viene prima di tutto.** Il modello deve rispondere
   alla dinamica della mano e al volume della chitarra come un amplificatore a
   valvole.
2. **Il suono deve essere simile allo stile di riferimento**, non la copia di un
   esemplare. Le imperfezioni dei modelli originali (ronzio, rumore, tolleranze,
   invecchiamento) non servono.
3. **Tempo reale**: latenza bassa e costo di CPU sostenibile in un plugin.

## Fuori dal progetto

- **Modello della cassa**: la cassa non si modella. Il plugin ha un convolutore
  per un IR registrato scelto dal musicista (vedi «Cassa»), che si spegne quando
  dopo c'è una cassa vera. Nessun IR è incluso: quelli gratuiti trovati non si
  possono ridistribuire.
- **Tremolo e vibrato** (anche quelli del Twin Reverb). Il riverbero c'è: vedi «Riverbero».
- Rumore, ronzio, microfonicità.

## Gli archetipi

Nel codice e nei documenti si usano nomi descrittivi (gli archetipi). Verso l'utente
ogni stile ha un nome che richiama il soprannome o il numero di modello dell'originale
senza il marchio, come i pedali overdrive (Scream 808, Gold Horse…): Vox, Fender,
Marshall e gli altri sono marchi e restano solo come riferimento tecnico. Il nome mostrato
cambia solo in `Archetype::display_name` e nei `#[name]` del plugin: gli id restano.

| Nome | Nome mostrato | Riferimento | Preamplificatore | Tone stack | Finale | Dove satura |
| --- | --- | --- | --- | --- | --- | --- |
| British Chime | Top Boost 30 | Vox AC30 Top Boost | ECC83, canale Top Boost | valori Top Boost nella forma FMV degli AC30 successivi | 4× EL84 in classe AB polarizzati di catodo, senza controreazione globale | soprattutto nel finale; comprime presto |
| American Clean | Blackface Twin | Fender Twin Reverb (blackface) | 12AX7, canale Vibrato | FMV con valori Fender: medi bassi | 4× 6L6 con controreazione | quasi solo a volume alto; resta pulito a lungo |
| British Crunch | Plexi 59 | Marshall Plexi (1959 Super Lead) | due triodi 12AX7 in cascata (canali uniti), cathode follower | FMV con valori Marshall dopo il cathode follower: medi alti | 4× EL34 con controreazione e presence | nel preamplificatore e, a master alto, nel finale |
| British Lead | Brit 800 | Marshall JCM800 2203 | tre triodi 12AX7 in cascata, il secondo è un cold clipper; cathode follower | come il Crunch | come il Crunch; il Master è il master volume | nel preamplificatore; il finale entra sopra Master 5 |
| Boutique Crunch | Wreck Express | Trainwreck Express | tre triodi 12AX7 in cascata, tone stack subito dopo il primo, nessun cathode follower | FMV con condensatori Marshall, Bass da 250k e Mid da 50k, pilotato dalla placca: Treble e Mid decidono quanto spingono gli stadi dopo | 2× EL34 su 3,4k, poca controreazione (4 dB), presence e master | nel preamplificatore; dal country rock pulito-crunch al lead |
| Modern High Gain | Lead 6160 | Peavey 5150 (canale lead) | quattro triodi 12AX7 in cascata, il secondo è un cold clipper; condensatori piccoli tra gli stadi e sulle placche; cathode follower | FMV dopo il cathode follower, slope 47k | 4× 6L6 con controreazione e presence; il Master è il post gain | tutto nel preamplificatore |
| American Lead | Solo 100 | Soldano SLO-100 (canale Overdrive) | quattro triodi 12AX7 in cascata, il terzo è un cold clipper da 39k dietro un partitore 470k / 1M; cathode follower | come il Lead, slope 47k | 4× 6L6 su 2,2k con controreazione forte (14 dB dallo schema, 22 tarata sulle catture NAM) e presence | tutto nel preamplificatore |
| Boutique Lead | Little Box | Friedman Small Box (canale 2) | tre triodi 12AX7 in cascata, il secondo polarizzato freddo (10k) ma bypassato; cathode follower | come il Lead | 2× EL34 su 3,4k con controreazione (22 dB, tarata sulle catture NAM) e presence | tutto nel preamplificatore |

Un archetipo è una **configurazione** di moduli comuni (quali, in che ordine, con
quali valori), non un motore a parte. Il British Lead è stato aggiunto così: una
configurazione nuova, più un terzo stadio facoltativo nella catena e una variante della
rete del Gain.

## Controlli uguali per tutti

| Controllo | Significato | Note per archetipo |
| --- | --- | --- |
| Style | archetipo | |
| Gain | saturazione del preamplificatore | |
| Bass, Mid, Treble | tone stack dell'archetipo | il Top Boost non ha Mid: al posto della 10k fissa c'è un potenziometro lineare da 20k, che a ore 12 vale 10k |
| Presence | alti nel finale | sul British Chime sostituisce il Cut, invertito; sul Twin (che non ha Presence) agisce sulla controreazione come sugli altri |
| Master | quanto si spinge il finale | il Plexi non ha master: a 10 si comporta come il Plexi a volume pieno |
| Output | livello d'uscita | non cambia il suono |
| Speaker load | carico di altoparlante simulato | attivo di default |

Le manopole vanno da 0 a 10. Per ogni archetipo la mappatura è calibrata perché
con tutto a ore 12 suoni **tipico** di quell'amplificatore.

Nel plugin ogni ampli ha tutti e sei i controlli (vedi «Interfaccia»): quelli del
pannello originale con i loro nomi e nel loro ordine; quelli che l'originale non ha
sono disegnati in grigio, nel posto che avrebbero su un pannello della stessa famiglia. Funzionano come gli altri:
i progetti salvati suonano come prima. Il motore resta lo stesso per tutti.

## La sensazione al tocco

Sono i fenomeni che il modello deve riprodurre con fedeltà, anche dove il resto
è semplificato:

1. **Corrente di griglia e bias shift** nei triodi: con la pennata forte la
   griglia conduce, il condensatore di accoppiamento si carica e il punto di
   lavoro si sposta. Il suono si rompe sull'attacco e "si riapre" mentre la nota
   decade. Serve un modello del triodo con la corrente di griglia (Koren o
   Dempwolf) e i condensatori di accoppiamento nel circuito, non un waveshaper
   statico.
2. **Condensatori di bypass dei catodi**: la loro carica cambia guadagno e
   risposta con la dinamica.
3. **Sag dell'alimentazione**: sugli accordi forti la tensione cala e
   l'amplificatore comprime, poi recupera. Forte su British Chime (raddrizzatore
   a valvola GZ34), medio su British Crunch (raddrizzatore a diodi, ma finale
   spinto), quasi assente su American Clean.
4. **Compressione del finale**: dipende dalla controreazione (nessuna sul Chime,
   media sul Crunch, forte sul Clean).
5. **Volume della chitarra**: abbassandolo il suono torna pulito senza perdere
   brillantezza. Lo ottengono i punti 1–4 se l'ingresso ha l'impedenza giusta;
   valutare una piccola simulazione del potenziometro di volume e del cavo
   (opzionale).
6. **Niente aliasing**: la saturazione genera armoniche sopra Nyquist, quindi le
   parti non lineari girano sovracampionate (4× di default; 1, 2 e 8 selezionabili).
7. **Latenza**: nessun lookahead. Il sovracampionamento usa filtri IIR half-band
   polifase (lo schema di HIIR di Laurent de Soras): ritardo di pochi campioni,
   fase non lineare solo vicino a Nyquist, nessuna latenza da dichiarare all'host.

## Carico di altoparlante

Il finale lavora contro l'impedenza di un altoparlante generico: picco di
risonanza nei bassi (circa 80–120 Hz) e impedenza crescente sugli acuti. Cambia
la risposta e la compressione del finale, anche quando dopo c'è un IR registrato
su carico resistivo. Modello: rete RLC equivalente vista attraverso il
trasformatore d'uscita. Con una cassa reale dopo un finale neutro va spento
(`Speaker load` off).

## Come si modella

| Parte | Metodo |
| --- | --- |
| Stadi a triodo, cathode follower | circuito con triodo non lineare (corrente di griglia inclusa), risolto per campione: metodo DK / spazio di stato con Newton-Raphson, oppure WDF con una radice non lineare |
| Tone stack (FMV, Top Boost) | lineari: filtri IIR di terzo ordine ricavati dalle funzioni di trasferimento, coefficienti ricalcolati quando cambia un controllo |
| Inverter di fase | coppia a coda lunga risolta come circuito all'avvio, curva statica in tabella |
| Finale push-pull | modello semplificato: pentodo/tetrodo push-pull con crossover, controreazione e presence come filtro nel loop |
| Trasformatore d'uscita | induttanza primaria che satura, in parallelo al carico; senza isteresi né induttanza di dispersione |
| Alimentazione | sag con raddrizzatore (valvola o diodi), resistenza e condensatore di filtro, pilotato dalla corrente media del finale |
| Carico di altoparlante | RLC equivalente |

Validazione: ogni stadio ha una simulazione ngspice di riferimento dello stesso
circuito. I test confrontano risposta in frequenza dei tone stack e curve di
trasferimento e dinamiche degli stadi non lineari entro una tolleranza.

## Sovracampionamento

`amp-core/src/oversample.rs`: stadi 2× in cascata, ciascuno con due catene di
all-pass del primo ordine. I coefficienti si calcolano all'avvio (progetto
ellittico di de Soras).

| Stadio | Coefficienti | Banda di transizione |
| --- | --- | --- |
| 1× → 2× | 12 | 0,03 (piatto fino a ~22,5 kHz a 48 kHz) |
| 2× → 4× | 6 | 0,2 |
| 4× → 8× | 4 | 0,3 |

Misure nei test, a 48 kHz: risposta piatta entro 0,1 dB fino a 18 kHz e
reiezione delle immagini oltre 130 dB. Su una sinusoide a 5 kHz saturata con
forza, l'aliasing peggiore passa da −17 dB (senza) a −87 dB (4×). L'ultimo valore
è il residuo a 23 kHz, nella banda di transizione e inudibile.

`Amp` passa ogni blocco all'oversampler, a pezzi di 256 campioni, e gli stadi
non lineari girano nella closure ad alta frequenza.

## Stadio a triodo

`amp-core/src/triode.rs`: stadio a catodo comune con 12AX7, risolto per campione
alla frequenza interna. Il circuito: condensatore d'ingresso, resistenza di fuga,
grid stopper, valvola, resistenza di placca, catodo con Rk e Ck.

- **Corrente di placca**: modello di Koren (mu 100, ex 1,4, kg1 1060, kp 600,
  kvb 300).
- **Corrente di griglia**: modello di Dempwolf. Carica il condensatore
  d'ingresso sulle pennate forti e sposta il bias (bias shift), poi torna a riposo.
- **Capacità degli elettrodi**: griglia-placca 1,7 pF, griglia-catodo 1,6 pF,
  placca-catodo 0,46 pF (datasheet RCA 12AX7, più un po' di cablaggio), come
  condensatori trapezoidali tra i nodi. La griglia-placca, moltiplicata dal
  guadagno (effetto Miller, circa 100 pF), con il grid stopper fa un passa-basso
  verso i 20 kHz che toglie le armoniche più alte prima dello stadio dopo. Con il
  4× l'aliasing peggiore del Lead passa da −35 a −44 dB a 1,2 kHz, quello del
  Chime da −42 a −51 dB a 2,5 kHz. All'ascolto la differenza è piccola. Il
  follower e l'invertitore non le hanno.
- **Soluzione**: condensatori trapezoidali, Newton-Raphson 3×3 sui nodi griglia,
  catodo e placca, con passo limitato. Il punto di lavoro si calcola all'avvio a
  condensatori aperti.

- **Impedenza della sorgente**: in serie al grid stopper c'è l'impedenza d'uscita di
  ciò che pilota la griglia (`set_source_impedance`). Può essere la placca precedente,
  `ra ∥ (rp + (mu+1)·rk)` con rk solo se non bypassato (38k per 100k bypassato, come
  il calcolatore di Ampbooks). Oppure la rete del Gain, del tone stack o del
  potenziometro, ricalcolata quando si gira la manopola.
  Più resistenza prima della griglia vuol dire che la corrente di griglia taglia
  presto il lato positivo, quindi lo stadio clippa su entrambi i lati e prevalgono
  le dispari, come nelle catture NAM (Valve Wizard, cap. 1, §1.14). Con questa
  modifica la distanza dai NAM è scesa su tutte le 12 catture di confronto (TW 6
  da 9,2 a 7,5, JCM800 G10 da 20,1 a 18,5).

Valori di `StageValues::ECC83_PREAMP`: B+ 250 V, Ra 100k, Rk 1,5k, Ck 22 µF,
Cin 22 nF, fuga 1M, stopper 68k. Punto di lavoro: placca 170,10 V, catodo
1,198 V, 0,80 mA.

Validazione con ngspice (`spice/triode_stage.cir`, stesso circuito con Koren e
Dempwolf come sorgenti B). Placca massima / minima:

| Ingresso | ngspice | Rust |
| --- | --- | --- |
| 0,01 V, 1 kHz | 170,70 / 169,50 V | entro lo 0,2% |
| 2 V, 200 Hz | 249,12 / 93,62 V | entro lo 0,2% |
| 8 V, 200 Hz | 250,00 / 83,21 V | entro lo 0,2% |

Il test `matches_ngspice` confronta questi valori.

Il preamplificatore completo del Crunch, simulato in ngspice con i carichi reciproci
tra gli stadi e le capacità, sui palm mute della DI di prova: il livello di Rust è
1 dB sopra, l'attacco è uguale o più marcato, e le bande da 1 a 20 kHz coincidono
entro 1 dB. Il calo d'attacco che si sente non nasce nel preamplificatore.

**Preamplificatore**: la catena di ogni archetipo è nella sezione "Catena del
preamplificatore"; finale, sag e altoparlante nelle sezioni che seguono.

**Livelli**: un campione di 1,0 è 1 V all'ingresso dell'amplificatore
(`FULL_SCALE_VOLTS`). Un pickup single coil dà picchi intorno a 0,5 V, un
humbucker intorno a 1 V: le DI vanno registrate (o scalate) così, perché la
saturazione dipende dal livello vero.

**CPU**: 23 s di audio con due stadi a 4× si elaborano in 2,8 s, circa 8 volte
più veloce del tempo reale su un core.

## Cathode follower

`amp-core/src/follower.rs`: 12AX7 con la placca all'alimentazione e 100k sul
catodo, collegato in continua alla placca dello stadio prima. La griglia sta alla
tensione di quella placca, poco sotto il catodo. Quando lo stadio prima va in
interdizione la sua placca sale, la griglia supera il catodo, la corrente di
griglia scorre nella resistenza in serie e la cima dell'onda si appiattisce: è il
clipping asimmetrico tipico del Plexi. Non ci sono condensatori: ogni campione è
un Newton 2×2.

- **Resistenza in serie**: grid stopper più l'impedenza d'uscita della placca che
  lo pilota, 270k + 60k sul Crunch. È un'approssimazione: la placca è trattata
  come una sorgente con quell'impedenza, non risolta insieme al follower.
- **Alimentazione**: 330 V. Il follower prende un nodo più alto degli stadi di
  guadagno (250 V per ora). A 250 V la valvola non regge la corrente del catodo e
  starebbe in conduzione di griglia anche a riposo.
- **Uscita**: pilota il tone stack come una sorgente da 1k. Il carico del tone
  stack sul follower non è modellato. Provato a risolverli insieme (DBR-179): contro
  ngspice l'errore sui picchi scendeva da 3 V a 0,01 V, ma contro le catture NAM
  (`amp-cli score`, vedi CALIBRATION.md) il Lead peggiorava del 16 % e il Modern del 5 %,
  anche ritarando `drive_db`. Non adottato: con i valori di circuito tarati sul modello
  attuale l'errore del follower è compensato altrove. Va riprovato insieme a una nuova
  taratura dei valori di circuito (patch nei file del progetto, `fedelta/`).

Validazione con ngspice (`spice/cathode_follower.cir`), con il follower pilotato
dalla placca di `ECC83_PREAMP` a riposo (170,10 V):

| Ingresso | ngspice: catodo max / min | Rust |
| --- | --- | --- |
| a riposo | 170,775 V | entro 0,01 V |
| ±1 V, 200 Hz | 171,761 / 169,789 V | entro 0,05 V |
| ±80 V, 200 Hz | 231,969 / 91,987 V | entro 0,05 V |

A ±80 V la cima sale di 61 V e il fondo scende di 79 V.

## Catena del preamplificatore

`amp-core/src/chain.rs`: un archetipo sceglie gli stadi, l'ordine e i valori.

| | American Clean | British Crunch | British Chime | British Lead | Boutique Crunch | Modern High Gain | American Lead | Boutique Lead |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Primo triodo | 100k, 1,5k ∥ 25 µF | 100k, 2,7k ∥ 0,68 µF, B+ 282 V | 220k, 1,5k ∥ 25 µF | 220k, 2,7k ∥ 0,68 µF | 100k, 1,5k ∥ 0,68 µF | 100k, 1,5k ∥ 0,68 µF, 470 pF sulla placca |220k, 1,8k ∥ 1 µF | 220k, 2,7k ∥ 0,68 µF |
| Poi | tone stack, Gain | Gain | Gain | Gain (mixer prima del pot) | tone stack (dalla placca), Gain | Gain (mixer prima del pot) |Gain (mixer 470k ∥ 2 nF prima del pot da 500k) | Gain (mixer prima del pot) |
| Secondo triodo | 100k, 1,5k ∥ 25 µF | 100k, 820 Ω ∥ 0,68 µF, B+ 282 V | 220k, 1,5k ∥ 25 µF | 100k, 10k senza bypass (cold clipper) | 100k, 1,5k ∥ 0,68 µF | 100k, 10k senza bypass (cold clipper), 1 nF sulla placca |100k, 1,8k ∥ 1 µF, 470k di griglia | 100k, 10k ∥ 0,68 µF (freddo ma bypassato) |
| Terzo triodo | — | — | — | 100k, 820 Ω senza bypass, fuga 470k | 100k, 820 Ω senza bypass, fuga 470k | 1 nF d'ingresso, 1,5k ∥ 1 µF, fuga 470k, 1 nF sulla placca |20 nF in un partitore 470k / 1M, 39k senza bypass (cold clipper), 1 nF sulla placca | 4,7 nF d'ingresso, 820 Ω senza bypass, fuga 470k |
| Quarto triodo | — | — | — | — | — | 2,2 nF d'ingresso, 1,5k senza bypass, fuga 470k, 2,2 nF sulla placca |20 nF, 220k di griglia, 220k, 1,8k ∥ 1 µF | — |
| Poi | — | cathode follower, tone stack | cathode follower (150k in serie), tone stack | cathode follower, tone stack | — | cathode follower, tone stack |cathode follower, tone stack | cathode follower, tone stack |

Il primo stadio prende la chitarra senza condensatore di accoppiamento.

- **Crunch**: i 0,68 µF sui due catodi alzano il guadagno solo sopra i bassi,
  quindi i bassi restano asciutti prima della saturazione. Valori del disegno Unicord
  del luglio 1970 (ricostruito in LiveWDF): il secondo catodo è 820 Ω ∥ 0,68 µF (prima
  era senza bypass), e gli stadi di guadagno stanno a 282 V dopo la resistenza da 10k
  (prima 250 V, il valore comune agli altri archetipi). Confrontato con un profilo NAM
  di un 1959 vero (catturato solo l'ampli, non distribuito con il progetto): con il
  bypass le armoniche tra 2 e 11 kHz salgono di 1–3 dB, verso quelle del profilo.
- **Crunch, il Gain**: non è un partitore ideale ma la rete del 1959 sul canale high
  treble (`amp-core/src/volume.rs`): accoppiamento da 2,2 nF (il 22 nF è del canale
  normal; fino a questa versione usavamo 22 nF per errore), pot da 1M logaritmico con il
  condensatore bright da 5 nF sulla parte alta, mixer 470k ∥ 470 pF verso il secondo
  triodo, caricato dal mixer dell'altro canale (volume a zero). Sotto il massimo il bright
  scavalca il pot sopra i bassi: a ore 12 passano gli acuti a −10 dB, 1 kHz a −11,7 dB e
  i 120 Hz a −25,7 dB, dove il partitore ideale dava −20 dB a tutte le frequenze. Al
  massimo 1–3 kHz passano a −7,5 dB e il Mi basso (82 Hz) a −12,7 dB: il 2,2 nF toglie
  bassi anche a volume pieno. Rispetto al profilo NAM il 22 nF lasciava 3–4 dB di troppo
  tra 160 e 400 Hz. È la "croccantezza" del Plexi: i bassi restano fuori dalla saturazione del
  secondo stadio. Introdotta perché all'ascolto il Crunch risultava gommoso.
  La griglia del secondo stadio è attaccata al mixer senza condensatore proprio, come sul
  1959 (`cin: 0` in `StageValues`: stadio accoppiato in continua). La griglia è un nodo della
  rete del Volume, risolta insieme allo stadio: nel campione la rete vale una tensione a vuoto
  dietro una resistenza (`Volume::open_circuit`, `grid_resistance`), lo stadio la usa come
  sorgente e la sua corrente di griglia torna nella rete (`Volume::commit`). Così sulle note
  forti la corrente di griglia carica il condensatore d'accoppiamento e quelli del mixer, la
  griglia scende e lo stadio lavora più freddo per qualche millisecondo, come in ngspice
  (`spice/crunch_v2_volume.cir`: prima 15 V di errore efficace sulla placca durante il colpo,
  ora meno di 0,01 V). Prima la rete dava solo la tensione a vuoto e la griglia vedeva una
  resistenza fissa da 270k con 940 pF: limitava la corrente di griglia ma non aveva memoria.
  Nell'ampli intero la differenza è piccola (distanza 0,17 sul profilo). Prima
  lo stadio aveva un suo 22 nF caricato attraverso uno stopper da 68k: con le note forti la
  griglia restava interdetta per mezzo ciclo e la seconda armonica saliva fino a −3 dB dalla
  fondamentale, contro i −22…−33 dB del profilo NAM (misurato con `amp-cli probe`, vedi
  [CALIBRATION.md](CALIBRATION.md)). Ora a 880 Hz e −18 dBFS è a −17 dB.
- **Crunch, ingressi uniti** (opzione "Jumped inputs", spenta di default): la chitarra va
  anche al canale normal, come col ponticello tra gli ingressi del 1959. Il suo triodo ha il
  catodo da 820 Ω tutto bypassato (250 µF), si accoppia con 22 nF al suo volume da 1M e il
  cursore raggiunge il secondo triodo attraverso il mixer 470k ∥ 470 pF che altrimenti va a
  massa. Il volume normal segue la manopola Gain. I due canali invertono entrambi, quindi si
  sommano in fase. A volume massimo la pendenza tra 82 Hz e 1 kHz quasi sparisce e il Mi
  basso guadagna più di 4 dB. Contro il NAM del Plexi "Driven", con Gain 7, Bass 1, Mid 8, la
  distanza media per bande scende da 0,92 a 0,62 dB. Resta un'opzione perché cambia il
  carattere dei bassi: l'attacco del Mi basso non cresce più col master come sul canale
  high treble da solo.
- **American Lead**: dallo schema dell'SLO-100 annotato da Rob Robinette, senza riferimenti
  audio (DBR-233). Il partitore 470k / 1M davanti al cold clipper è il suo equivalente di
  Thevenin (`StageValues::divider`: due terzi del segnale attraverso 320k). Il loop effetti
  tra i due cathode follower (circa −2 dB netti) non c'è. Drive −1 dB (quello del Lead quando è stato scritto); il livello
  porta l'archetipo al volume degli altri a ore 12. Da tarare sulle catture.
- **Boutique Lead**: Friedman non pubblica lo schema (DBR-234). La topologia è quella dei
  tracciati in giro e dello schema del BE-100: una cascata come il 2203, ma il secondo stadio
  tiene la polarizzazione fredda (10k) con il bypass da 0,68 µF, quindi satura forte e
  asimmetrico con tutto il guadagno; 4,7 nF nel terzo stadio, dove il tracciato dice 2,2 nF
  (nota di Fractal Audio sull'ampli vero). Drive −4 dB come il Lead: a −1 il finale saturava già a Master 5 e Treble perdeva effetto. Valori tipici, da verificare sulle catture.
- **Lead**: lo schema del 2203. Il Gain ha il mixer 470k ∥ 470 pF **prima** del pot da
  1M (bright da 470 pF): al massimo i bassi passano circa 3,5 dB sotto gli acuti, e il pot
  pilota direttamente la griglia del secondo stadio. Il secondo stadio, con 10k di catodo
  senza bypass, a riposo è vicino all'interdizione (placca al 91% della B+) e taglia di netto
  la parte bassa dell'onda: è il cold clipper che dà al 2203 la sua compressione. Dove gli
  schemi differiscono (fuga del terzo stadio) ci sono valori tipici. Il terzo stadio c'è solo
  in questa catena (`Chain::v3`).
- **Boutique Crunch**: ispirato al Trainwreck Express, l'ampli da country rock e classic rock. Il tone stack con valori Marshall (pot dei Treble da 250k) sta subito dopo il primo triodo e lo pilota la placca da 100k, come su un Fender: la sua perdita viene prima del guadagno, quindi Treble e Mid fanno anche da Gain per i due stadi dopo. Niente cathode follower. Il finale ha due EL34 su 3,4k e solo 4 dB di controreazione. Tarato su tre catture NAM di un TW Express vero (TONE3000, fuori dal repo), a Gain 6,2, 7,5 e 10: con il finale del Crunch (quattro EL34, 8 dB) e i pot del Marshall (Bass 1M, Mid 25k) ogni fit abbassava la controreazione e il Bass e alzava il Mid. Con Bass da 250k, Mid da 50k e il nuovo finale, alle manopole della cattura a Gain 6,2 la distanza scende da 14,2 a 11.
- **Modern High Gain**: ispirato al canale lead del 5150. Quattro stadi in cascata, il secondo è un cold clipper come sul 2203. Quello che lo distingue è il filtraggio: condensatori d'accoppiamento piccoli (1 e 2,2 nF verso 470k) tagliano i bassi prima che arrivino agli stadi che saturano, e un condensatore in parallelo al resistore di placca (`StageValues::c_plate`) su quasi ogni stadio taglia gli acuti. La risposta a piccolo segnale della cattura NAM di un 5150 II (canale lead, Gain 5) è una campana stretta intorno a 1,6 kHz: −16 dB a 160 Hz, −35 dB a 12,5 kHz. Il primo abbozzo senza quei condensatori aveva 23 dB di acuti in più; con questi valori la distanza dal riferimento scende da 40 a 15. Il finale ha quattro 6L6 con controreazione e presence; il Master fa da post gain. Tarato su tre catture del canale lead (Gain 3, 5 e 10): tutte volevano il finale spinto 13–19 dB in meno (`drive_db` da −10 a −25, con `level_db` +22 per lo stesso volume del Crunch a ore 12) e il preamplificatore più saturo, con la Presence al massimo. Con quei valori la distanza a Gain 5 scende a 13. Resta più dinamico del vero (fattore di cresta) e il livello a cui sono state fatte le catture non è noto: il resto è in DBR-201.
- **Chime**: i valori sono tipici, non la copia di uno schema. Manca ancora il
  condensatore "bright" sul volume.

CPU: 23 s di audio sul Crunch in 3,7 s, circa 6 volte più veloce del tempo reale.

## Finale

`amp-core/src/power.rs`: inverter di fase, pentodi push-pull nel trasformatore
d'uscita, controreazione e presence. Gira alla frequenza sovracampionata, dopo
il Master (pot audio più ripido del Gain: circa −30 dB a ore 12).

- **Inverter di fase** (`amp-core/src/inverter.rs`): coppia a coda lunga 12AX7
  risolta come circuito (Koren per le placche, Dempwolf per le griglie): due
  placche con carichi diversi, resistenza di polarizzazione e coda, la seconda
  griglia a massa per il segnale, la prima pilotata attraverso 47k (lì scorre la
  sua corrente di griglia). Le due uscite hanno guadagni diversi (la seconda è
  pilotata solo dalla coda) e limiti diversi: una placca sale fino a B+ quando
  il suo triodo si interdice, l'altra scende solo quanto lo permettono il triodo
  che conduce e la coda. I condensatori della coppia sono grandi e non hanno
  memoria utile all'audio, quindi la curva è statica: si risolve con Newton
  all'avvio, 1025 punti su una griglia `asinh` (fitta a riposo, rada nella
  saturazione), e il thread audio interpola. Costa come la tanh di prima.
  `Amp::new` costruisce le tre curve una volta: il cambio di stile le copia
  soltanto, senza calcoli sul thread audio.

  Prima era una tanh simmetrica (guadagno 27, ±70 V). L'ha sostituita una misura:
  con Gain 5,9 e Master 8 l'ingresso dell'inverter supera metà della sua
  escursione nel 60–70% dei campioni, quindi è la saturazione principale a
  volume alto.

  | | American Clean | British Crunch | British Chime |
  | --- | --- | --- | --- |
  | B+ | 420 V | 340 V | 300 V |
  | Placche (invertente / non invertente) | 82k / 100k | 82k / 100k | 100k / 100k |
  | Polarizzazione / coda | 1k / 22k | 470 / 10k | 1k / 47k |
  | Guadagno a riposo, per lato | −27 / +30 | −31 / +33 | −29 / +28 |
  | Escursione non invertente / invertente | −108…+102 / −191…+95 V | −110…+121 / −159…+114 V | −64…+66 / −101…+66 V |

  Il Crunch è il 1959; Clean e Chime hanno valori tipici. Validazione con
  ngspice (`spice/phase_inverter.cir` per il riposo,
  `spice/phase_inverter_sweep.cir` per la curva): riposo entro 0,01 V, curva
  entro 0,1 V da −40 a +40 V d'ingresso.
- **Accoppiamento e corrente di griglia**: ogni lato ha il suo condensatore di
  accoppiamento e la resistenza di polarizzazione. Quando le griglie finali
  superano il catodo assorbono corrente, il condensatore si carica e la
  polarizzazione si sposta (blocking), poi recupera.
- **Pentodi** (`amp-core/src/pentode.rs`): l'EL34 segue il modello generico di
  pentodo di Ayumi Nakabayashi (v3.10, 2008), tarato sulle curve intere del
  datasheet; 6L6GC ed EL84 restano col modello di Koren, con i parametri entro il
  10–13% dai datasheet. Le placche si muovono contro il carico riflesso da un
  trasformatore ideale a presa centrale, `Raa/4` per metà avvolgimento. Al
  ginocchio la corrente smette di crescere e l'uscita si appiattisce.
  Nel modello di Koren il ginocchio è un arcotangente, più morbido delle valvole
  vere: a 460 V di schermo e 10 V di placca dava quasi tre volte la corrente
  dell'EL34 di Ayumi (188 contro 66 mA a griglia zero), e conduceva il 25–50% in
  più dappertutto. In quello di Ayumi la corrente di placca si ferma a un limite
  di carica spaziale che cresce come Va^1,5 (ginocchio netto, arrotondato su
  1 mA per il metodo di Newton), e lo schermo prende la corrente di catodo che la
  placca non può prendere: circa un ottavo a placca alta, quasi tutta a placca
  bassa. Con questo modello la polarizzazione per 35 mA a riposo esce −41,5 V,
  contro i −42 V dello schema del 1959. Il modulo lo confronta con il
  sottocircuito pubblicato in ngspice su 36 punti (entro l'1%) e ne calcola le
  derivate in modo esatto (numeri duali). La corrente di griglia del modello è
  lasciata fuori: il finale ha la sua. Il carico è descritto sotto.
- **Trasformatore d'uscita**: l'induttanza del primario sta in parallelo al
  carico. Prima il trasformatore era ideale, e lasciava passare anche la
  continua: con l'inverter asimmetrico l'uscita portava circa 7 V di DC verso
  l'altoparlante (in un ampli vero non ci arrivano). Ora la corrente
  magnetizzante cresce con il flusso (l'integrale della tensione): lineare a
  basso livello, poi con la quinta potenza del flusso oltre il ginocchio del
  nucleo. Sulle note basse e forti questa corrente si somma a quella del carico,
  le placche arrivano prima al ginocchio e l'uscita si schiaccia. Le note sopra
  80 Hz non cambiano. L'induttore è un compagno trapezoidale con la pendenza presa
  al flusso del campione prima: resta lineare nel campione, quindi la soluzione
  dell'uscita non cambia e il costo è nullo. Senza isteresi: alle frequenze in
  gioco conta poco, e costerebbe uno stato in più per ogni campione.

  | | American Clean | British Crunch | British Chime |
  | --- | --- | --- | --- |
  | Induttanza primaria (placca–placca) | 25 H | 35 H | 40 H |
  | Saturazione a piena escursione sotto | 30 Hz | 45 Hz | 55 Hz |

  I valori sono tipici, non misurati. Sul Chime, senza controreazione, l'angolo
  è a circa 20 Hz (−3 dB); sul Crunch a Master 10, a 41 Hz l'armonica
  fondamentale cala di 1,2 dB e la distorsione sale dall'11% al 26%.
- **Polarizzazione**: fissa (griglia regolata per la corrente a riposo) su Clean
  e Crunch, di catodo sul Chime. Lì la tensione del catodo sale con la corrente
  media e lo stadio comprime sulle note lunghe.
- **Controreazione**: l'uscita torna all'ingresso dell'inverter **nello stesso
  campione**, risolta con il metodo della secante. Un campione di ritardo rende
  instabile l'anello: ci ho provato. β si calcola dal guadagno ad anello aperto a
  riposo, così la riduzione di guadagno è quella di progetto. La partenza dalla
  previsione lineare e la pendenza del campione prima chiudono quasi sempre in
  due valutazioni. La tolleranza è 10 µV più 10⁻⁴ dell'uscita: stretta a riposo
  (una tolleranza fissa di 1 mV lasciava un residuo a −113 dBFS nel silenzio),
  larga sulle grandi escursioni, dove risparmia valutazioni. Con il nuovo inverter
  e questa tolleranza il Crunch costa il 15% in meno di prima.
- **Presence**: con la controreazione riduce la controreazione sopra 2 kHz (fino
  al 90%). Sul Chime, che non ha controreazione, apre un filtro taglia-alti
  sulla differenza tra le due uscite dell'inverter (il Cut sta tra le due
  placche): è il Cut al contrario.

| | American Clean | British Crunch | British Chime |
| --- | --- | --- | --- |
| Valvole | 4× 6L6GC | 4× EL34 | 4× EL84 |
| B+ / griglia schermo | 460 / 450 V | 470 / 460 V | 330 / 320 V |
| Raa | 2k | 1,7k | 4k |
| Polarizzazione | fissa, 35 mA a valvola | fissa, 35 mA a valvola | catodo, 50 Ω e 500 µF |
| Accoppiamento | 100 nF, 220k | 22 nF, 220k | 100 nF, 220k |
| Controreazione | 12 dB | 8 dB | nessuna |
| Presence | sulla controreazione | sulla controreazione | apre il Cut |

Il condensatore di catodo del Chime (500 µF) è scelto per un recupero di circa
25 ms, non copiato.

Validazione con ngspice (`spice/push_pull.cir`): lo stadio d'uscita del Crunch
in statica, con le griglie al bias ± a. Uscita a 1, 10, 30 e 60 V di pilotaggio:
7,93, 86,56, 333,44 e 449,26 V, uguali entro 0,01 V.

Uscita: mezzo primario all'alimentazione = 0,5 (−6 dBFS).

CPU: 23 s di audio sul Crunch in 6,4 s, circa 3,6 volte più veloce del tempo
reale su un core di questa macchina. Il finale costa circa quanto il
preamplificatore. Con sag e altoparlante: 21 s in 6,7 s.

## Alimentazione e altoparlante

**Sag**: il raddrizzatore carica il condensatore di filtro attraverso la sua
resistenza interna, le valvole finali (placche e schermi) lo scaricano. Il
raddrizzatore non assorbe corrente, quindi tra le pennate la tensione torna su
con la costante R·C. La tensione a vuoto è scelta perché a riposo B+ sia quella
nominale; lo schermo segue B+ con la sua caduta a riposo. Inverter di fase e
preamplificatore restano su un'alimentazione fissa.

**Resistenze di schermo** (British Crunch): come nel disegno del 1970, gli schermi
di ogni coppia di EL34 prendono la B+ attraverso 500 Ω. La tensione di schermo è
quindi un'incognita: si risolve con il metodo di Newton insieme all'uscita (un
passo per iterazione dell'uscita, poi fino in fondo a fine campione), con le
derivate rispetto allo schermo del modello di Ayumi. Quando le valvole saturano,
la corrente di schermo sale e la tensione cala: in statico, con ±60 V sulle
griglie, lo schermo del lato che conduce scende da 470 a 276 V (ngspice,
`spice/push_pull.cir`). Il finale comprime così in modo graduale invece di
fermarsi a un tetto fisso. A riposo la polarizzazione per 35 mA esce −42,0 V,
come nello schema. Gli altri archetipi non hanno resistenza di schermo
(`screen_r: 0`).

**Catena di filtri** (British Crunch e Lead): dopo il serbatoio, una bobina di
filtro (5 H, 70 Ω) porta la B+ al nodo degli schermi con il suo 50 µF; la placca
resta sul serbatoio. Bobina e condensatore sono due stati in più (Eulero
semi-implicito), con risonanza attorno ai 10 Hz: sulle note forti il nodo degli
schermi cala e rimbalza, invece di seguire la B+ istantaneamente. Più a valle, le
resistenze di caduta e i condensatori verso l'inverter di fase e il
preamplificatore seguono quel calo con una costante di tempo di 0,4 s
(`Supply::preamp_tau`). Ogni pochi campioni gli stadi del preamplificatore e il
cathode follower ricevono la B+ abbassata (`set_supply_droop`); l'inverter, che è
una tabella, scala ingresso e uscita in proporzione alla sua alimentazione.
Dopo un secondo forte la caduta vista dal preamplificatore è di qualche volt e
torna in qualche secondo. Contro il NAM cambia poco (bassi +0,2 dB): l'effetto è
il "respiro" lento sugli accordi tenuti, non il timbro.

**Valvole non accoppiate** (British Crunch e Lead): la seconda coppia di EL34 è il
6% più debole della prima (`mismatch`), come un quartetto comprato senza
selezione. Con un'unica polarizzazione per i due lati, la coppia debole sta a
riposo circa 2 mA sotto. Il primario porta la differenza come corrente
magnetizzante: il trasformatore parte dal suo flusso di riposo, così il silenzio
resta silenzio, e la saturazione del nucleo arriva prima da un lato che
dall'altro. Su una nota pulita la seconda armonica sale dallo 0,8% (dovuto
all'inverter) all'1,2%. In ngspice (`spice/push_pull.cir`, `wb=0.94`) l'uscita
statica con le griglie a riposo è già a 1,6 V invece di zero. All'ascolto e contro
il NAM l'effetto è minimo: è un dettaglio di realismo, non un cambio di timbro.

| | American Clean | British Crunch | British Chime |
| --- | --- | --- | --- |
| Raddrizzatore | diodi | diodi | GZ34 |
| Resistenza interna | 40 Ω | 45 Ω | 250 Ω |
| Condensatore | 70 µF | 50 µF | 32 µF |
| Calo di B+ a piena potenza, 100 Hz, carico resistivo | ~6 V (1%) | ~22 V (5%) | ~23 V (7%) |

Sul Chime il sag si somma alla polarizzazione di catodo: è l'archetipo più
cedevole al tocco.

**Altoparlante**: un altoparlante da 8 Ω nella sua cassa, la bobina (6,5 Ω e
0,6 mH ∥ 30 Ω) in serie con la risonanza del cono (R ∥ L ∥ C), visto attraverso
il trasformatore e scalato perché 8 Ω valgano `Raa/4`. Due casse:

| Cassa | Stili | Risonanza | Picco |
| --- | --- | --- | --- |
| `OPEN_BACK` (combo aperto) | Clean, Chime | 100 Hz, Q 3 | circa 41 Ω |
| `CLOSED_4X12` | Crunch, Lead | 118 Hz, Q 2 | circa 21 Ω |

Il 4x12 chiuso: l'aria intrappolata irrigidisce i coni e porta la risonanza dai 75 Hz
del Greenback in aria libera (datasheet Celestion) ai 118 Hz misurati su un Marshall
1960B; le perdite della cassa tengono il picco più basso e largo (altezza stimata).
Prima il Crunch usava il picco da 41 Ω: sui palm mute gonfiava la fondamentale per
circa 10 ms dopo il colpo e ammorbidiva l'attacco. Spegnendo solo la risonanza
l'attacco tornava uguale a quello su una resistenza; spegnendo solo la bobina, no.
Impedenza del combo aperto: circa 41 Ω a 100 Hz, 7 Ω a 400 Hz, 20 Ω a 5 kHz, 29 Ω
a 10 kHz. I
30 Ω in parallelo alla bobina sono le perdite per correnti parassite: senza,
l'impedenza cresce senza limite in alto, e quando i pentodi commutano forte la
tensione d'uscita salta oltre ciò che il solutore riesce a seguire (è successo:
lo stato divergeva). Bobina e risonanza sono modelli compagni trapezoidali. Nel campione il carico è lineare, `i = g·v − j`,
quindi entra nel Newton dell'uscita senza costi in più. Il test confronta
l'impedenza discreta con quella analitica entro l'1%.

Effetto rispetto al carico resistivo, a piccolo segnale (100 Hz e 5 kHz contro
400 Hz): sul Chime, senza controreazione, i pentodi sono quasi un generatore di
corrente e l'uscita segue l'impedenza, +14 dB e +9 dB. Con la controreazione
molto meno: +4 e +4 dB sul Crunch, +2,5 e +2,5 dB sul Clean.

## Taratura a ore 12

Ogni catena ha due valori in più, scelti misurando e non copiati:
`drive_db` tra il Master e il finale, per quanto il finale lavora con tutto a
ore 12, e `level_db` sull'uscita, per un volume simile tra i tre stili.

| | American Clean | British Crunch | British Chime | British Lead |
| --- | --- | --- | --- | --- |
| `drive_db` | +14 dB | +22 dB | −26 dB | −4 dB |
| `level_db` | +14,8 dB | −6,3 dB | −4,8 dB | −1,5 dB |
| A ore 12 (DI di Wright) | pulito, 9–10 dB di margine | il finale comprime | rompe | distorce nel preamplificatore |

**Crunch, perché +22 dB**: tarato sul profilo NAM del Plexi "Driven" con la taratura
automatica (timbro, dinamica nel tempo e fattore di cresta). Il NAM distorce soprattutto nel
finale: col vecchio +4 dB l'ottimizzatore portava il Master a 10 e chiedeva ancora circa 12 dB
di spinta in più e 5 dB in meno nel preamplificatore. Con +22 dB il suono del NAM arriva a
Master 9 (Input −1,6 dB, Gain 8, Bass 0, Mid 8, Treble 8, Presence 0); Master 10 lascia 6 dB
di margine oltre. La distanza nella dinamica scende da 3,8 a 1,2 dB, quella di timbro sale da
0,67 a 1,0 dB per circa 1,5 dB di alti in più, che non vengono dalla controreazione (la
taratura la lascia a 8 dB). Le misure del gonfiore qui sotto sono precedenti a questa
taratura.

**Lead, perché −4 dB**: il preamplificatore saturo dà già tutta la sua escursione. Con
+4 dB, come il Crunch, il finale saturava già a Master 5 e i bassi si gonfiavano più che sul
Crunch. Misura del gonfiore (test `british_lead_keeps_the_bass_tighter_than_the_crunch`):
mi basso stoppato, attacco (primi 15 ms) diviso 40–80 ms, sopra i 600 Hz meno sotto i 120 Hz;
più alto vuol dire più spugnoso. Gain 7:

| Master | Crunch | Lead (+4 dB) | Lead (−4 dB) |
| --- | --- | --- | --- |
| 3 | 1,7 dB | 0,6 dB | 0,7 dB |
| 5 | 1,6 dB | 3,0 dB | 1,0 dB |
| 6,5 | 1,0 dB | 3,6 dB | 3,3 dB |
| 8 | 1,5 dB | 3,6 dB | 3,4 dB |

Con il finale pulito il preamplificatore del Lead si gonfia di 0,7 dB: il gonfiore viene dal
finale (altoparlante, trasformatore, blocking), come già misurato sul Crunch. Il Lead resta
quindi più stretto del Crunch fino a Master 5; sopra, come un 2203 col master alto, entra il
finale.

Il Chime ha bisogno di −26 dB perché gli EL84 senza controreazione arrivano a
piena potenza con una decina di volt di griglia: senza trim era già saturo col
Master a 2. Con tutto a ore 12 i tre stili escono a circa −20 dBFS RMS, entro
6 dB l'uno dall'altro (test `archetypes_match_in_level_at_noon`). La taratura
all'ascolto con le DI dell'utente resta da fare (passo 8).

**Ingresso**: `Controls::input_db` (0 dB nel core: 1,0 = 1 V). Il plugin ha il
parametro Input a +12 dB: con le pennate forti a −12 dBFS nella scheda audio,
all'ampli arriva circa 1 V.

## Pedale overdrive

Davanti all'ampli c'è un overdrive, spento di default, con quattro tipi scelti da un menu a tendina sotto il nome: **Scream 808**, **Super Drive**, **Gold Horse** e **Blue Pre**, nomi che ricordano gli originali senza i loro marchi (sotto, «Altri tipi»). Lo Scream 808, il tipo di default, è ispirato al TS808 (`amp-core/src/overdrive.rs`), spento di default. È un blocco a sé (`amp-core/src/pedal.rs`), con il suo sovracampionamento (lo stesso fattore dell'ampli) e il trim d'ingresso dell'ampli per sentire la chitarra in volt come la sentirebbe l'ampli: così può stare ovunque nella riga, anche dopo l'ampli o la cassa.

- Ingresso: passa alto a 20 Hz (il condensatore d'ingresso del pedale).
- Stadio di clipping: l'operazionale non invertente con 4,7 kΩ e 56 nF verso massa (passa alto a circa 600 Hz: per questo il TS taglia i bassi e spinge i medi) e, in controreazione, 51 kΩ più il potenziometro Drive da 1 MΩ in parallelo a 51 pF e ai due diodi al silicio in antiparallelo. La tensione sulla controreazione si risolve con Newton a ogni campione (trapezi per i condensatori); l'uscita è l'ingresso più quella tensione, limitata dall'alimentazione a ±4,5 V. I diodi sono simmetrici: armoniche dispari.
- Tone: un passa basso il cui angolo il Tone sposta da 850 Hz (0) a 2,5 kHz (10), con una curva al quadrato (quasi tutto il cambiamento nella seconda metà), poi un passa basso fisso a 18,5 kHz.
- Level: quasi lineare, fino a +1,2 dB.

Il Drive segue una curva audio, il Tone la curva al quadrato descritta sopra e il Level una lineare; scorrono senza scatti, e con il pedale spento il segnale è identico a prima (test `overdrive_off_leaves_the_amp_untouched`). Nel plugin: interruttore Overdrive e manopole Drive, Tone e Level.

Taratura: lo schema del TS808 dà la struttura; condensatore verso massa, potenziometro Drive, Tone e Level sono stati tarati su nove catture NAM di un TS9 vero a diverse posizioni delle manopole (TONE3000, fuori dal repo), con un segnale di prova a più livelli e frequenze. La distanza media (risposta, guadagno, armoniche) è scesa da 13,6 con i valori dello schema a 5,3. Il vecchio Tone (una quota di alti miscelata) non riusciva a scurire abbastanza: il pedale vero taglia molto sopra 1–2 kHz anche con il Tone a metà. Le prove a orecchio si fanno con `amp-cli render --od --od-drive --od-tone --od-level --od-type`.

### Altri tipi

Gli altri tre tipi usano lo stesso circuito (`OverdriveValues` in `amp-core/src/overdrive.rs`) con altri valori e i pezzi che hanno intorno: uno stadio pulito prima dell'operazionale, un potenziometro nel ramo verso massa, diodi in controreazione in numero diverso nei due versi, diodi verso massa dopo l'operazionale, il pulito sommato dopo il clipping, e un Tone che può essere un passa basso mobile o uno shelf attivo sugli acuti. Le manopole restano le stesse tre (Drive, Tone, Level), come i controlli condivisi degli ampli.

| Tipo | Riferimento | Cosa cambia rispetto allo Scream 808 |
| --- | --- | --- |
| Super Drive | Boss SD-1 | Drive da 1M con 33k fisso, 100 pF in parallelo, 47 nF verso massa (720 Hz); tre diodi, due in un verso e uno nell'altro: clipping asimmetrico, con armoniche pari. Tone più aperto (1–3,5 kHz) |
| Gold Horse | Klon Centaur | Guadagno 1 + 422k / (17k + pot da 100k), da 4,6 a 26 nei medi, con 82 nF verso massa e 390 pF in controreazione (gobba verso 1 kHz); niente diodi in controreazione: satura sulle alimentazioni a ±4,5 V, poi diodi al germanio verso massa attraverso 1k. Il pulito si somma dopo, sempre meno salendo col Gain (seconda sezione del potenziometro), più un percorso fisso che tiene i bassi sotto i 106 Hz. Treble: shelf attivo da 408 Hz, da −8 a +18 dB. Il Drive qui è lineare |
| Blue Pre | Xotic BB Preamp | Uno stadio a transistor (circa ×3) prima dell'operazionale, 100 nF verso massa (bassi più pieni), due diodi in serie per verso (più headroom, simmetrico), Tone come Treble attivo di ±15 dB intorno a 2 kHz; il Bass del pedale resta piatto |

I valori vengono da schemi e analisi pubbliche e sono tipici, non misurati: non sono ancora tarati su catture NAM come lo Scream 808. Il Level di ogni tipo è tarato perché con tutte le manopole a ore 12 il pedale da solo abbia lo stesso volume RMS dello Scream 808 sulla DI di prova (entro 0,1 dB). Cambiare tipo con il pedale acceso lo sfuma via (circa 140 ms), scambia il circuito e lo sfuma di nuovo dentro. Nel plugin il tipo è il parametro `od_type` (id `green`, `yellow`, `gold`, `blue`, nell'ordine del menu; le copie hanno `od2_od_type` e così via), di default `green`: i progetti salvati prima suonano come prima.

## Delay

Il blocco delay (`amp-core/src/delay.rs`) sta dopo la cassa e prima dei filtri dell'Out, al
tasso dell'host: le ripetute portano tutto il suono dell'ampli e restano fuori dalla sua
saturazione, come con un delay in studio o nel loop effetti. Ordine del segnale nel plugin e
nell'app: gate, poi i blocchi nell'ordine della riga (di default pedale, ampli, cassa, delay),
poi i filtri dell'Out. Spento di default; nella griglia è un pedale largo 1, fino a 4 copie,
dove si vuole.

Tre tipi, con gli stessi controlli (Time, Feedback, Tone, Mix) e lo stesso anello di feedback:

| Tipo | Riferimento | Modello | Time |
| --- | --- | --- | --- |
| Analog | pedali a BBD (DM-2, Memory Man) | filtro anti-aliasing, chip bucket brigade al suo clock (due da 4096 stadi), filtro di ricostruzione | 20–600 ms |
| Tape | eco a nastro (Space Echo, Echoplex) | testina di registrazione che satura, nastro con wow e flutter, banda della testina di lettura, motore con inerzia | 50–1000 ms |
| Digital | | linea pulita letta tra i campioni | 20–2000 ms |

- **Analog**: Time regola il clock come il potenziometro del pedale (`clock = stadi / (2 · tempo)`):
  a 600 ms il chip gira a 6,8 kHz e le ripetute si scuriscono e fanno aliasing; girando Time il
  pitch scivola. I due filtri sono Butterworth del quarto ordine a 3,4 kHz (valori tipici di
  questi pedali, non copiati da uno schema), scritti come somma di sezioni complesse del primo
  ordine: con l'ingresso tenuto costante nel campione hanno una soluzione esatta in ogni istante,
  quindi si calcolano proprio sui fronti del clock, che cadono tra i campioni audio. È il metodo
  di Holters e Parker (DAFx 2018): niente ricampionamento né interpolazione. I secchi saturano
  dolcemente verso +1,6 dBFS.
- **Tape**: saturazione morbida alla registrazione; lettura con un passa-alto a 70 Hz e un
  passa-basso del quarto ordine a 5 kHz con un piccolo picco; la velocità oscilla con un wow
  casuale lento (rumore filtrato a 1 Hz, ±0,25%) e un flutter a 6,5 Hz (±0,06%). Un cambio di
  Time arriva in circa 0,6 s, come un motore che accelera. I valori sono tipici, non misurati.
  Prima idea per una versione più fedele: l'isteresi del nastro (Jiles-Atherton, come ChowTape).
- **Comune**: Feedback rimanda la ripetuta in ingresso attraverso Tone (passa-basso da 1,2 a
  16 kHz; sugli originali analogici non c'è, a 10 resta solo il loro circuito) e un passa-alto a
  90 Hz, quindi le ripetute si scuriscono e si assottigliano; la saturazione del tipo le tiene
  limitate anche con Feedback al massimo. Mix è il livello delle ripetute sopra il segnale
  diretto, che passa sempre intero (a 10 la prima ripetuta è forte quanto la nota).
- **Spento**: il blocco smette di mandare segnale nella linea e le ripetute già partite si
  spengono da sole (trails). Se non è mai stato acceso l'uscita è uguale all'ingresso, campione
  per campione. Cambiare tipo mentre suona sfuma il blocco in 10 ms e riparte con le linee vuote.
- **Parametri dell'host**: `dly_on`, `dly_type` (analog, tape, digital), `dly_time` (ms),
  `dly_fb`, `dly_tone`, `dly_mix`. Il Time è uno solo per i tre tipi: ognuno lo limita al suo
  intervallo.
- **Ascolto**: `amp-cli render in.wav out.wav --cab --delay analog --delay-time 380`.

## Riverbero

Il blocco riverbero (`amp-core/src/reverb.rs`) sta dove lo si mette nella griglia, prima dei filtri dell'Out.
Entra mono ed esce stereo quando l'uscita ha due canali: ogni lato legge il riverbero da prese
sue, scorrelate. Il segnale diretto passa sempre intero; Mix aggiunge il riverbero (curva al
quadrato: a ore 12 il riverbero è a −12 dB). Spento di default; nella griglia è un pedale largo
1, fino a 4 copie, in qualsiasi riga e colonna. Esce stereo solo quello in fondo alla riga
principale, quando tutti i rami si sono già uniti (`Grid::stereo_reverb`): dopo di lui non c'è
altro blocco mono. Gli altri lavorano in mono, come un pedale riverbero davanti all'ampli o in
un ramo.

Nel riverbero il suono non viene da un circuito ma da molle, lastre o sale, quindi l'approccio è
ibrido (deciso con Daniele il 17/12/2026): lo schema dove c'è, un modello o un algoritmo nostro
dove non c'è. Niente IR, per lo stesso problema di licenza della cassa.

| Tipo | Modello | Decay (RT60, da 0 a 10) |
| --- | --- | --- |
| Spring | circuito della vasca Fender AB763 / 6G15 attorno a due molle dispersive | 0,8–5 s |
| Room | FDN a 8 linee, piccolo, poca modulazione, pre-delay 4 ms | 0,3–2,5 s |
| Plate | FDN più denso e chiaro, pre-delay 1 ms | 0,7–6 s |
| Hall | FDN grande e modulato, pre-delay 22 ms | 1,2–10 s |

- **Spring**: il driver è una 12AT7 con le due metà in parallelo sul trasformatore della vasca,
  e prima c'è il condensatore da 500 pF verso 1M, quindi alla vasca arrivano solo medi e alti.
  Sulle pennate forti il driver satura (lo "splash"). Si risolve con lo stesso stadio a triodo
  dei preamplificatori: carico di 45,6k e catodo di 4,4k per una metà, B+ alzato perché il
  trasformatore non fa caduta in continua. La recovery è uno stadio 12AX7 sulla bobina d'uscita
  (2,25k). La vasca sono due molle, ognuna un anello con 48 allpass "stirati" (Välimäki, Parker
  e Abel, JAES 2010) che ritardano i bassi più degli alti: ogni eco è un chirp che scende, il
  "drip". L'anello è filtrato sotto i 4,3 kHz. I guadagni dei due stadi a piccolo segnale si
  dividono via, così il circuito aggiunge colore e saturazione ma non cambia il livello.
- **Room, Plate, Hall**: quattro allpass in serie per diffondere, poi una rete di 8 linee con
  matrice di Householder, guadagni calcolati per l'RT60 e un passa-basso in ogni linea (Tone).
  La lunghezza delle linee è modulata di poco, perché la coda non suoni metallica.
- **Comune**: Tone va da scuro a chiaro (smorzamento degli alti nella coda); i tipi sono tarati
  per suonare forti uguale con lo stesso Mix (entro 6 dB, test `kinds_sound_about_as_loud`).
  Cambiare tipo sfuma il riverbero in 10 ms e riparte vuoto. Spento, la coda sfuma in 10 ms e
  il blocco non calcola più niente (niente trails, al contrario del delay).
- **Parametri dell'host**: `rev_on`, `rev_type` (spring, room, plate, hall), `rev_decay`,
  `rev_tone`, `rev_mix`.
- **Ascolto**: `amp-cli render in.wav out.wav --cab --reverb spring --rev-mix 5` (WAV stereo,
  con la coda).

## Impostazioni per stile

Ogni stile ha le sue manopole (Gain, Bass, Mid, Treble, Presence, Master) e il suo Output:
cambiando stile tornano le sue. Input, canale d'ingresso, Speaker load e cassa restano
comuni, perché dipendono dalla chitarra, dalla scheda audio e dalla cassa, non dall'ampli.
Nel plugin c'è un gruppo di parametri per stile: American Clean tiene gli id di prima
(`gain`, `output`…), British Crunch, British Chime, British Lead, Boutique Crunch e Modern High Gain li hanno
con il prefisso `crunch_`, `chime_`, `lead_`, `boutique_` e `modern_`.
Un progetto salvato prima ritrova le sue manopole sull'American Clean.

Output parte da 0 dB per tutti gli stili: il livello proprio di ogni archetipo
(`Chain::level_db`) li porta già allo stesso volume a ore 12. Regola (Daniele, dicembre
2026): con tutte le manopole a 5 ogni ampli deve suonare allo stesso volume sulla sua DI.
La misura è `amp-cli level <DI.wav>` (vedi CALIBRATION.md): Input come lo mette Input Auto
(picco a 1 V), manopole a ore 12, cassa approssimata da filtri, loudness BS.1770; il
bersaglio è −27 LUFS lì, cioè −18 LUFS (`OUTPUT_TARGET_LUFS`) con una IR a energia
unitaria come nel plugin. Ogni stile entro ±0,5 dB, altrimenti il comando fallisce e
stampa la correzione di `level_db`. Va rifatto dopo ogni modifica che cambia il livello di
un ampli, e per ogni ampli nuovo. Con le chitarre sintetiche di
`archetypes_come_out_at_the_same_loudness_at_noon` (amp-cli) gli stili restano intorno al
bersaglio ma si allargano su circa 5 dB: il test controlla solo la media.
−18 LUFS lascia al Clean, che ha i picchi più alti, una pennata forte sotto 0 dBFS.

Un progetto salvato prima tiene l'Output che aveva (−12 dB su Crunch, Lead, Boutique e
Modern): lì il volume cambia, e Output Auto lo rimette a posto.

## Livelli automatici

`amp-core/src/levels.rs`, con lo stato condiviso tra finestra e audio in
`amp-ir/src/levels.rs` (solo atomici). Plugin e app fanno lo stesso.

- **Input Auto**: la finestra chiede una calibrazione; l'audio ascolta il segnale grezzo
  (prima di Input) per 6 s e prende il picco più alto. Input diventa il guadagno che
  porta quel picco a 1 V (`CALIBRATION_TARGET_VOLTS`), nei limiti del parametro
  (−12…+30 dB). Sotto −60 dBFS risponde "nessun segnale". Il risultato è scritto nel
  parametro dalla finestra, come un gesto dell'utente: l'host lo registra e lo salva.
  Una calibrazione e non un adattamento continuo, perché il livello d'ingresso è parte
  del suono: una regolazione continua farebbe da compressore davanti all'ampli.
- **Output Auto**: come Input Auto, una calibrazione su richiesta e non un adattamento
  continuo. L'audio ascolta l'uscita (dopo Output e cassa) per 6 s e ne misura la loudness
  (BS.1770: pesatura K, blocchi di 400 ms, gate assoluto a −70 LUFS e relativo a −10 LU,
  così le pause non contano). Output cambia di quanto serve per arrivare a −18 LUFS, nei
  limiti del parametro (−24…+12 dB). Serve dopo aver cambiato Gain, Master o cassa.
  Prima c'era un Output automatico continuo (un guadagno che inseguiva l'RMS della
  chitarra grezza) ed è stato tolto: cambiava il livello mentre si suonava e annullava la
  differenza di volume tra Master e Gain. Questo invece agisce solo quando lo si preme. Il
  parametro `autoout` non esiste più: un progetto che lo aveva lo ignora.

Origine: il musicista suonava con Input a +9 dB e la sua DI ha i picchi a −3,4 dBFS,
cioè circa 2 V all'ampli, il doppio del riferimento.

## Real time

- **Solutore dell'uscita**: il residuo cresce in modo stretto con l'uscita
  (pendenza ≥ 1), quindi la radice è unica e sta tra i limiti dati dalla corrente
  massima di ciascun lato. Newton protetto: un passo che esce dall'intervallo
  diventa una bisezione. Converge sempre. Un Newton che resta fermo (passo sotto
  la tolleranza) ha trovato la radice anche se sta su un estremo dell'intervallo:
  prima lo si trattava come un'uscita e si bisecava l'intervallo intero fino alla
  tolleranza, fino a 30 passi in più nei campioni peggiori. Ogni Newton parte dal tentativo del
  secante della controreazione, non dall'uscita del campione prima. Sotto 0 V la
  corrente di placca è piatta e lo è anche la sua derivata: prima non lo era, e
  il Newton rallentava nei momenti di flyback.
- **Protezione**: se lo stato del finale diventasse non finito, si azzera invece
  di lasciare il plugin muto.
- **Sovracampionamento secondo il sample rate**: 4× fino a 48 kHz, 2× a
  88,2–96 kHz, nessuno da 176,4 kHz (`Factor::for_rate`). Gli stadi non lineari
  costano uguale a ogni sample rate dell'host.
- **Costo** (`cargo run --release -p amp-core --example realtime`): blocchi da
  64 campioni, accordi forti ogni mezzo secondo, ogni blocco misurato tre volte
  tenendo il tempo più basso. Su un core di questa macchina Linux, in percentuale
  della durata del blocco: media 21–34%, 99,9° percentile entro il 51%, massimo
  entro il 64%, per i tre stili, a ore 12 e con tutto a 10, a 44,1, 48 e 96 kHz.
- **Blocco peggiore sul DI** (`amp-cli bench DI.wav`): il DI di Daniele a
  96 kHz in blocchi da 64 campioni, ogni modello a ore 12 e con Gain e Master a
  10; per blocco il più veloce di tre passaggi. Conta il blocco peggiore, non la
  media: è quello che fa il click. Da misurare per ogni stile nuovo.
- **Allocazioni**: la build debug del plugin ha `assert_process_allocs`, che
  interrompe il processo alla prima allocazione sul thread audio. Passa i test di
  elaborazione di `clap-validator` (30 su 30 tra quelli eseguiti).
- **Denormali**: nih-plug attiva flush-to-zero durante `process`.
- **Test di stress** (`survives_hard_attacks_flat_out`): accordi forti, tutto a
  10, con l'altoparlante, nei tre stili: uscita finita, limitata e mai muta. Ha
  trovato due divergenze, ora corrette. `Speaker load` off
torna al carico resistivo.

## Tone stack

`amp-core/src/tonestack.rs`: i tre archetipi usano la topologia FMV (treble,
middle, bass), ciascuno con i suoi valori. Il circuito è risolto per nodi:
condensatori trapezoidali, cioè la trasformata bilineare del circuito analogico.
La matrice dipende solo dalle manopole: la sua inversa si ricalcola quando una
manopola si muove (al massimo ogni 16 campioni interni) e ogni campione costa un
prodotto matrice-vettore 6×6. Lo stato dei condensatori resta, quindi girare una
manopola non fa click. Gira alla frequenza sovracampionata: niente
deformazione della bilineare in banda audio.

| | American Clean | British Crunch | British Chime |
| --- | --- | --- | --- |
| Riferimento | Twin Reverb AB763 | 1959 Super Lead | AC30 Top Boost |
| Slope | 100k | 33k | 100k |
| Treble | 250 pF, 250k log | 470 pF, 220k lin | 50 pF, 1M lin |
| Bass | 100 nF, 250k log | 22 nF, 1M log | 22 nF, 1M log |
| Mid | 47 nF, 10k log | 22 nF, 25k log | 22 nF, 20k lin |
| Pilotato da | placca del primo triodo (38k) | cathode follower (1k, ideale per ora) | cathode follower (1k, ideale per ora) |
| Posizione | tra i due stadi | dopo i due stadi | dopo i due stadi |

Curva log: 10% della resistenza a ore 12. Carico: 1M per tutti.

La posizione conta quanto i valori. Sull'American Clean la perdita del tone
stack (da −20 a −32 dB a ore 12, secondo la frequenza) sta prima del secondo stadio, quindi resta pulito
anche a Gain alto, come il Twin. Sui due British l'equalizzazione arriva dopo la
saturazione. Finché non c'è il finale, uno stack che chiude la catena è
normalizzato a 0 dB a 500 Hz con le manopole a ore 12, così i livelli restano
confrontabili.

Il Top Boost originale degli anni '60 ha una topologia un po' diversa. Usiamo la
forma FMV degli AC30 successivi con i valori Top Boost: è lo stile che conta, non
la copia.

Validazione: `spice/tone_stacks.cir` calcola con ngspice la risposta dei tre stack
in due posizioni delle manopole a 100 Hz, 300 Hz, 1 kHz, 3 kHz e 8 kHz. Il test
`matches_ngspice` confronta la risposta analogica entro 0,01 dB. Un secondo test
verifica che lo stack digitale segua quello analogico entro 0,05 dB. Il costo di
CPU non cambia in modo misurabile: 23 s di audio in 2,8 s.

## Ingressi di prova

- `di/fetch.sh` scarica due DI di chitarra vera dal dataset di Alec Wright
  (GPL-3.0, modello di chitarra sconosciuto). Restano fuori da git: dettagli in
  `di/README.md`.
- `amp-cli synth` genera una frase di circa 21 s (note singole a forza
  crescente, accordi, power chord, arpeggio) con un modello di corda
  Karplus-Strong, il filtro a pettine della posizione del pickup e la risonanza
  RLC del pickup: single coil al manico (stile Strat) o humbucker al ponte
  (stile Les Paul).
- Le DI personali vanno in `di/` e restano fuori da git.

## Architettura

```
amp-core/    il modello: nessuna dipendenza da plugin o scheda audio
amp-cli/     elabora WAV offline: test d'ascolto, misure, confronto con ngspice
amp-ir/      file degli IR della cassa: cartella, lettura WAV, passaggio al thread audio
amp-ui/      l'interfaccia come dati: griglia, blocchi, facce; nessuna libreria grafica
amp-ui-egui/ disegna amp-ui con egui
amp-plugin/  nih-plug: parametri dell'host → Controls, finestra con la griglia; si consegna il VST3
amp-app/     l'app standalone (bin amp-sim-app): audio con cpal, finestra con eframe
packaging/   Info.plist dell'app per Mac
xtask/       bundle del plugin: cargo xtask bundle amp-plugin --release
```

Regole del percorso audio (`Amp::process` e tutto ciò che chiama):

- niente allocazioni, lock, I/O o chiamate bloccanti. Nel plugin in debug
  `assert_process_allocs` interrompe chi alloca;
- i buffer si dimensionano in `Amp::new` / `Amp::set_sample_rate`;
- ogni controllo è smussato (`Smoothed`), così girare una manopola non fa click;
- elaborazione mono: su una traccia stereo (o nell'app con una scheda a due
  ingressi) il plugin elabora il canale scelto con **Input channel** (Input 1 o
  Input 2, id `inch`) e lo copia su tutte le uscite. Layout: 1→1, 2→2 e 1→2.

## Interfaccia

La finestra del plugin è una **griglia di blocchi** (vedi «Griglia» qui sotto), con il segnale
che va da sinistra (In) a destra (Out). Ogni cella è vuota oppure contiene un blocco:
**pedale** (l'overdrive), **ampli**, **cassa** (il convolutore per l'IR), **delay** o **riverbero**.

| Regola | Perché |
| --- | --- |
| fino a 4 pedali, 2 ampli, 2 casse, 4 delay e 4 riverberi | ogni copia ha i suoi parametri nell'host, che devono essere fissi |
| rami paralleli dove si vuole, blocchi in qualsiasi ordine, anche i riverberi | ogni blocco è indipendente e il DSP li fa girare come sono disegnati; è stereo solo il riverbero in fondo alla riga principale dopo che tutti i rami si sono uniti, gli altri blocchi sono mono |
| ogni blocco si toglie, anche l'ampli | un blocco fuori dalla griglia è in bypass; i suoi parametri restano |

**Due viste.** Nella vista **catena** ogni blocco è una piastrella semplice, alta un'unità e
larga quanto il suo formato: nome (per l'ampli il modello), un disegnino del blocco, una riga su
com'è regolato (Drive, IR, gate, filtri) e la spia di accensione, che con un clic lo mette in
bypass (in grigio). Qui si sistema la catena: si trascina una piastrella su un'altra cella per
spostarla, × la toglie, il + di una cella vuota offre i blocchi; In e Out si tolgono e tornano
con «+ IN» / «+ OUT». Sotto la griglia: «−» sotto una colonna vuota la toglie, «+ COLUMN» ne aggiunge
una prima dell'Out, «+ BRANCH» aggiunge un ramo su tutte le colonne prima del riverbero
stereo (tutte, se non c'è). Sopra ogni ramo, «‹ ›» spostano dove si stacca e dove si riunisce; «×» toglie un ramo
vuoto. Sotto ancora, per ogni percorso, livello (−30…+6 dB) e pan, trascinando di lato (doppio
clic: valore di default). Se la
catena non sta nella finestra scorre sull'asse x (rotella o trascinamento). Un clic su un
blocco lo fa crescere fino alla vista **modulo**: la sua faccia, grande e opaca, con i
controlli attivi; intorno resta la catena, sfocata e in trasparenza (egui non ha il blur: la
catena è disegnata nove volte, spostata di pochi pixel e molto trasparente, sotto un velo nero).
Un clic su quello sfondo, come Chain o Esc, torna alla catena; ‹ › (o le frecce) passano al
blocco vicino.
La mini-mappa nella barra in alto dice dove si è e porta agli altri blocchi.

**Facce.** Ogni modulo è disegnato in modo schematico, linee bianche su nero, con
un solo colore d'accento (ambra) per le spie e per il valore che si sta
cambiando. Ogni faccia ha la sua misura e tutte usano la stessa scala, così i
moduli restano in proporzione: il pedale è alto e stretto, l'ampli è una
**testata** larga e bassa (maniglia, tela con la targhetta che sceglie il modello,
pannello con ingresso, manopole in fila e spia), la cassa una 4×12
quadrata con la griglia quadrata (i coni distano fra loro quanto dal bordo, in
orizzontale e in verticale) e sotto la scelta dell'IR, cartella, rescan e interruttore. In ha il jack della chitarra e il noise gate, Out i due filtri
con le loro spie e il jack d'uscita. Nei controlli si segue l'originale: nomi e ordine del
pannello. I controlli che l'originale non ha restano, in grigio e nel posto che
avrebbero su un pannello della stessa famiglia (il Mid del Chime nel tone stack, il
Master del Crunch prima del volume come sul 2203), perché agiscono sul suono come sempre: toglierli (fermandoli a ore 12)
cambiava il suono dei progetti già salvati.

| Ampli | Pannello originale | Solo nel modello (in grigio) |
| --- | --- | --- |
| British Chime | Volume, Treble, Bass, Cut, Master (il Cut è Presence al contrario) | Mid, tra Treble e Bass |
| American Clean | Volume, Treble, Middle, Bass | Presence e Master, dopo il Bass |
| British Crunch | Presence, Bass, Middle, Treble, Volume I, Jumper | Master, prima del Volume I |
| British Lead | Presence, Bass, Middle, Treble, Master, Pre-amp | |
| Boutique Crunch | Volume, Treble, Middle, Bass, Presence, Master | |
| Modern High Gain | Pre Gain, Low, Mid, High, Post Gain, Presence | |
| American Lead | Preamp, Bass, Middle, Treble, Master, Presence | |
| Boutique Lead | Presence, Bass, Middle, Treble, Volume, Gain | |

Non ci sono ancora: il Volume II del 1959 (due volumi al posto di Gain più
Jumper: tocca la rete del volume nel DSP), il Resonance del 5150, il Depth dell'SLO, il Thump e il Bright dello Small Box, il vibrato del Twin
(fuori dal progetto); il riverbero è un blocco a sé.

**Griglia.** Il rack di 5 slot è diventato una griglia di blocchi tra un
blocco **In** e un blocco **Out**, tutti e due removibili (il gate sta nell'In, i filtri
nell'Out). La riga in alto è la catena principale e attraversa tutte le colonne; ogni riga sotto
è un **ramo parallelo** che copre un tratto di colonne: il segnale si divide subito prima del
tratto, passa per i blocchi del ramo insieme alla catena principale e si riunisce subito dopo.
Così ci si può dividere dopo qualunque blocco e riunirsi prima dell'Out.

| Regola | Valore |
| --- | --- |
| righe | fino a 4: la principale e 3 rami |
| colonne | fino a 8, In e Out esclusi |
| larghezza dei blocchi (altezza sempre 1) | In e Out ½, pedale 1, cassa 1, ampli 2; 3 è per blocchi futuri |
| copie per tipo | pedale 4, ampli 2, cassa 2, delay 4, riverbero 4, ognuna con i suoi parametri (i parametri dell'host devono essere fissi) |
| blocco spento | sempre bypass, anche l'ampli: il segnale passa pulito |
| unione dei rami | livello e pan per ramo |

La griglia contiene solo dove stanno i blocchi (`amp_ui::grid`); acceso/spento e il mix dei rami
sono parametri dell'host, così si automatizzano. Si salva nel progetto come testo
(`persist = "grid"`, `Grid::encode`, che inizia con la versione `g1`); un progetto salvato con il
rack (`persist = "rack"`, che resta solo per aprirli) si apre con `Grid::from_rack_bits`: gli
stessi slot nella riga principale, con In e Out. Il thread audio non legge il testo: sa quali
blocchi ci sono da un `AtomicU64` e prende la griglia stessa (è `Copy`) con `try_lock`,
tenendo quella di prima se il lock è occupato.

**Percorsi** (`amp_ir::rig`, `amp_core::mix`). Il plugin e l'app fanno girare la griglia con lo
stesso `Rig`: il gate, poi colonna per colonna (`Grid::for_each_step`) i rami che partono lì
prendono una copia del segnale della riga principale, girano i blocchi della riga e dei rami,
e i rami che finiscono lì si sommano alla riga principale al loro livello, in mono. Un ramo che
arriva all'ultima colonna va all'Out accanto alla riga principale: lì ogni percorso ha anche il
suo pan (a potenza costante, il centro a guadagno unitario su ogni lato), e l'uscita è stereo.
Con il riverbero il pan della riga principale bilancia i due lati del suo segnale stereo. Su
un'uscita mono tutto si somma. Parametri nuovi dell'host: `row0_lvl`…`row3_lvl`,
`row0_pan`…`row3_pan` (riga 0 la principale).

**Copie** (`Host::select`). Ogni copia di un blocco è un blocco a sé, con i suoi parametri: la
prima tiene gli id di prima (`style`, `gain`…, `od_on`…, `cab`, `amp_on`, `jumped`, IR in
`cab-ir`), le altre li hanno nuovi con un prefisso: `amp2_…` per il secondo ampli (stile,
manopole di ogni stile, `amp2_jumped`, `amp2_amp_on`), `od2_…`, `od3_…`, `od4_…` per i pedali,
`cab2` e l'IR in `cab2-ir` per la seconda cassa, `dly2_…`…`dly4_…` per i delay e
`rev2_…`…`rev4_…` per i riverberi (il primo tiene `dly_on`…, `rev_on`…). Le facce non sanno quale copia mostrano: prima
di disegnare una piastrella o una faccia il renderer chiama `Host::select` con il blocco, e i
binding, il modello d'ampli e l'IR si riferiscono a quella copia. Tra un frame e l'altro resta
la prima copia di ogni tipo, o il blocco aperto nella vista modulo: l'Output della barra in basso
è di quell'ampli. Input, gate, carico del cono e filtri restano uno solo per tutti. Il «+» di
una cella vuota aggiunge la prima copia libera; le piastrelle delle copie dopo la prima hanno il
numero nel nome («OVERDRIVE 2», «BRITISH LEAD 2»).

**In, Out e bypass** (`amp_core::gate`, `amp_core::filters`). Il blocco In ha un **noise
gate**, spento di default: un inseguitore di picco sulla chitarra, prima di ogni blocco,
lo apre sopra la soglia (−90…−20 dBFS, default −60) e lo chiude 6 dB sotto, dopo 40 ms;
l'apertura dura mezzo millisecondo, la chiusura il Release (5–500 ms, default 80). Il blocco
Out ha un **passa-alto** (20–400 Hz, default 80) e un **passa-basso** (2–20 kHz, default 8k),
12 dB/ottava (Butterworth), spenti di default e dopo la cassa: filtri a variabili di stato in
forma TPT, che restano stabili mentre si gira la frequenza. Ogni blocco spento è un
**bypass**, con una dissolvenza breve: l'ampli spento lascia passare quello che riceve al livello d'ingresso, qualunque sia il trim, e non viene calcolato. Parametri nuovi
dell'host: `amp_on`, `gate_on`, `gate_thr`, `gate_rel`, `hpf_on`, `hpf_hz`, `lpf_on`, `lpf_hz`.

**Design system.** I valori del look stanno in un posto solo, `amp_ui::theme`, senza
librerie grafiche; `amp_ui_egui::theme` li traduce in colori egui. Niente si disegna con un
colore che non è lì.

| Token | Dove |
| --- | --- |
| `BLACK` | fondo di tutto |
| `WHITE` | linee e testo principali |
| `GREY` | linee e testo secondari (circa 7:1 sul nero) |
| `MUTED` | etichette che restano leggibili ma fanno un passo indietro (mini-mappa) |
| `OFF` | controlli spenti e quelli che il pannello originale non ha |
| `BORDER` | bordo di pulsanti e campi a riposo |
| `DIM` | bordi delle celle e separatori dentro una faccia, bordo dei meter |
| `RULE` | righe tra le barre della finestra |
| `FAINT` | trame (tela della griglia) e la parte vuota dei meter |
| `ACCENT` (ambra) | spie, valore che si sta cambiando, selezione, livello dei meter |
| `ALERT` (rosso) | qualcosa non va: meter a fondo scala, errore audio |
| `OK` (verde) | qualcosa funziona, nella barra di stato: audio attivo |

Linee: 1,5 punti per i contorni (`line::NORMAL`), 1 per i dettagli (`line::FINE`), scalate
con la faccia. I **meter** sono rettangoli piatti: vuoti in `FAINT`, pieni in `ACCENT` da
−60 dBFS a 0, in `ALERT` a fondo scala, con il livello in dB scritto sopra
(`amp_ui_egui::meter`); il picco scende di 1 dB per fotogramma. Nell'app, accanto a IN e OUT,
il meter **CPU** (`amp_ui_egui::load_meter`) dice quanto del tempo di ogni buffer passa il
callback audio a calcolare (il massimo tra un fotogramma e l'altro, che poi scende dell'1% per
fotogramma); dall'80% è in `ALERT`, perché a 100% il suono si interrompe.

**Icona.** Una testata a linee bianche su nero, con quattro manopole e la spia ambra, su un
quadrato arrotondato. È disegnata in codice (`amp_ui::icon::rgba`), così non ci sono immagini
in git: l'app la usa per la finestra (barra del titolo e barra delle applicazioni su Windows),
e per il pacchetto Mac `packaging/macos/icon.sh` la scrive a tutte le misure
(`cargo run -p amp-ui --example icon -- DIR`) e la impacchetta con `iconutil` in
`AppIcon.icns`. Su Windows `amp-app/build.rs` scrive un `.ico` (`amp_ui::icon::ico`, PNG da 16
a 256 pixel) e lo incorpora nell'eseguibile con `winresource`, così Esplora file, il menu Start e
i collegamenti mostrano l'icona; le due dipendenze di build servono solo compilando su Windows.
I plugin (VST3, CLAP) non hanno un'icona: le DAW non ne mostrano.

**Stack.** egui, lo stesso dell'app standalone, per ora. Le primitive sono
separate dal disegno, così cambiare toolkit vuol dire scrivere un renderer e
basta:

- `amp-ui`: la griglia, i tipi di blocco e le facce come dati (forme, controlli
  con nome originale, posizione e parametro collegato, in unità della faccia;
  la testata è 600 × 260, il pedale 176 × 360). Nessuna libreria grafica. Il trait `Host` è ciò che un renderer
  legge e cambia.
- `amp-ui-egui`: disegna la griglia con egui (`chain.rs`: le piastrelle e lo zoom sulla
  faccia; `lib.rs`: le facce e i controlli).
  `cargo run -p amp-ui-egui --example preview` lo apre in una finestra sua, con
  valori in memoria, per lavorare sull'aspetto senza un host.
- `amp-plugin`: implementa `Host` sui parametri dell'host e aggiunge le due
  barre (Input con Auto e canale; Speaker load e Output).
  `cargo run -p amp-plugin --features standalone --example window -- --backend dummy`
  apre la finestra vera del plugin senza host, per guardarla (per suonare c'è
  l'app).
- `amp-app`: implementa `Host` sulle impostazioni salvate in `settings.json`
  e usa la stessa griglia e le stesse barre del plugin, con in più i misuratori
  d'ingresso e d'uscita, la barra di stato dell'audio e il pannello apribile
  **Audio settings**.

I plugin commerciali di simulazione sono in gran parte C++ con JUCE e grafica a
bitmap (fotografie o render 3D, manopole a filmstrip). Se servisse quell'aspetto
basterebbe un renderer che disegna immagini al posto delle linee; le facce
restano.

## Cassa

Dopo il finale, se è caricato un IR, `amp_core::Cabinet` lo convolve senza
latenza: i primi 128 campioni dell'IR come FIR diretto, il resto in partizioni
da 128 campioni convolte in frequenza (overlap-save uniforme, FFT da 256), ognuna
un blocco più tardi, cioè proprio quando serve la sua uscita. Il costo è un paio
di FFT e una moltiplicazione complessa per partizione ogni 128 campioni. L'IR
viene ricampionato al sample rate del progetto, tagliato a 0,5 s e scalato a
energia unitaria (`amp_core::prepare_ir`, lo stesso di `amp-cli`).

- Gli IR sono i `.wav` della cartella `~/Music/Oxidize Amps/IR` (`AMP_SIM_IR_DIR` la
  sostituisce, per i test). Finché esiste solo la vecchia `~/Music/Amp Sim/IR` si usa
  quella, così il cambio di nome non perde gli IR; `install.sh` la sposta nella nuova. La finestra li elenca in un menu; il nome del file
  scelto si salva col progetto (`cab-ir`). La prima volta, senza una scelta
  salvata, il plugin prende il primo file della cartella.
- **Cab** (id `cab`) inserisce o esclude la cassa con una dissolvenza di 10 ms;
  esclusa, la convoluzione non gira.
- Il file si legge e si prepara fuori dal thread audio: nella finestra, o in
  `initialize` (apertura del progetto, cambio di sample rate). Il thread audio
  prende la cassa nuova con `try_lock` e lascia la vecchia nello slot, che la
  finestra libera: non si blocca e non libera memoria.

## IR per i test d'ascolto

L'uscita "nuda" di un amplificatore saturo suona aspra. Per ascoltare i render,
`amp-cli --cab` passa il risultato per l'IR dell'archetipo (convoluzione FFT
offline). L'IR viene ricampionato se serve e scalato a energia unitaria, così le
casse si confrontano a volume simile. `irs/fetch.sh` scarica quattro IR (Vox AC30,
Fender Twin Reverb, Marshall 1960AHW, 4x12 con Vintage 30) e ne verifica l'hash.
Restano fuori da git perché la licenza non ne permette la ridistribuzione: dettagli
in `irs/README.md`.

Gli IR si scelgono anche per quanto in fretta si spengono. Un IR con riflessioni
spalma l'attacco delle note quanto un compressore: sui palm mute della DI di prova
(Crunch, Gain 6, Master 6), con l'IR Allure usato prima il picco dei primi 3 ms
superava i 7 ms seguenti di 0,3 dB, con il 1960AHW di 1,0 dB (la DI: 3 dB). Nei medi
gli IR nuovi danno il 90% dell'energia entro 2–4 ms; l'Allure del Crunch 7,6 ms,
quello del Chime 17 ms (un'eco di stanza).

## Plugin per Mac

`packaging/macos/install.sh` compila plugin e app sul Mac stesso dal codice di `main` (o di
un branch con `--branch`, per provare una PR prima del merge) e scarica gli IR. La prima
volta installa Rust con rustup; il codice resta in `~/Library/Caches/amp-sim/src`, così le
volte dopo si ricompila solo quello che è cambiato. Per scaricare da GitHub git passa dalla
GitHub CLI (`gh`) autenticata (era nato per un repository privato), senza toccare la
configurazione globale di git;
gli IR arrivano dalla copia pubblica e se ne verifica l'hash. Con `--ci` scarica invece
l'ultima build verde del workflow macOS; con `--release` scarica e installa l'ultima versione
pubblicata, con `--bundles DIR` installa plugin e app già compilati che trova in `DIR` (è
quello che fa il pacchetto della release, vedi «Rilasci e sito»). La CI lo controlla con
`shellcheck`.

Compila sul Mac perché a dicembre 2026 le build macOS su GitHub Actions avevano esaurito i
minuti gratuiti del mese: su un repository privato i minuti macOS contano dieci volte, e
pagare non è un'opzione. Il VST3 compilato così è solo per l'architettura del Mac che lo
compila (non universale) e non passa dal validatore Steinberg.

`.github/workflows/macos.yml` quindi non gira a ogni PR né a ogni merge: si lancia a mano
(**Run workflow**) e lo chiama il workflow **Release**. Le PR hanno la CI Linux, che compila
anche il VST3. Un solo job:

1. compila il VST3 universale (Intel e Apple Silicon) con
   `cargo xtask bundle-universal amp-plugin --release --features vst3`;
2. lo firma ad hoc (`codesign --sign -`), perché Apple Silicon rifiuta il codice
   non firmato;
3. lo controlla con il validatore ufficiale di Steinberg (VST3 SDK, tag fissato
   nel workflow, tenuto in cache): 47 test, tutti passati anche su Linux;
4. lo carica come artifact `Oxidize-Amps-VST3-macOS`, zippato con `ditto` per non
   perdere permessi e firma.

Poi, nello stesso job, l'app:

1. compila `amp-sim-app` per i due processori e li unisce con `lipo`;
2. lo mette in `Oxidize Amps.app` con `packaging/macos/Info.plist`. Serve
   `NSMicrophoneUsageDescription`: senza, macOS dà all'app silenzio al posto
   dell'ingresso della scheda audio. Firma ad hoc;
3. avvia l'app per 10 secondi (il runner non ha una scheda audio: la finestra lo
   dice) e fallisce se esce o va in panic. Carica lo screenshot
   (`Oxidize-Amps-App-window`) e l'app zippata (`Oxidize-Amps-App-macOS`).

Infine `packaging/macos/package-release.sh` mette insieme il pacchetto della release,
`Oxidize-Amps-macOS` (vedi «Rilasci e sito»).

## App standalone

`amp-app` non usa il wrapper standalone di nih-plug: quello apre un dispositivo
solo con esattamente i canali del layout del plugin, non lascia cambiare scheda
mentre gira e, se non riesce, passa in silenzio a un backend fittizio. Le prime
prove su un Mac sono rimaste mute per questo. L'app ha invece un pannello
**Audio settings**, come le app dei simulatori d'ampli:

- dispositivo d'ingresso e d'uscita (o quelli di sistema), l'ingresso della
  chitarra tra tutti quelli del dispositivo, la coppia d'uscite, sample rate e
  buffer (32–1024); ogni cambio (e il pulsante **Restart audio**) chiude subito gli
  stream e li riapre dopo due secondi, perché CoreAudio e i driver USB si assestino:
  cambi di fila spostano in avanti l'unico riavvio. Tutto si salva in
  `~/Library/Application Support/Amp Sim/settings.json` con i controlli;
- ogni dispositivo si apre con tutti i suoi canali (cpal, CoreAudio). La
  callback d'ingresso prende il canale della chitarra e lo spinge in un ring
  buffer lock-free (`rtrb`); quella d'uscita ne legge un blocco, lo passa per
  `Amp` e `CabStage` e lo scrive sulla coppia scelta, silenzio sulle altre.
  L'uscita parte quando il ring ha un buffer di campioni; se resta a secco conta
  un dropout e riparte, se cresce (due dispositivi con clock diversi) salta
  avanti. Latenza: circa tre buffer;
- misuratori di picco d'ingresso e d'uscita e lo stato dell'audio (o l'errore)
  in cima alla finestra, così si vede subito se arriva segnale.

I controlli, tutti e sei gli stili e la griglia sono quelli del plugin (con i blocchi
fuori dalla griglia spenti e gli stessi valori di partenza); la cassa e la cartella
degli IR sono le stesse (`amp-ir`), e tutto si salva in `settings.json`.

**Finestra del plugin**: egui tramite `nih_plug_egui`, su OpenGL. Ogni widget è
un parametro dell'host, quindi automazione e vista generica restano allineate. Su
Linux non si apre in un server X senza GPU: baseview vuole una configurazione
sRGB che il rendering software di Mesa non offre. La finestra dell'app (eframe)
si apre anche lì.

Non è firmato con un certificato Apple né notarizzato: chi lo installa toglie la
quarantena con `xattr`. Passi per l'utente: `docs/MAC.md`.

## Licenze

- **Progetto**: GPLv3 o successiva (`LICENSE`, `license` in `Cargo.toml`), con il
  codice pubblico. Scelta di dicembre 2026 per distribuire plugin e app a chiunque: i
  binding VST3 usati da nih-plug sono GPLv3, quindi chi riceve il VST3 deve poter avere
  il codice con la stessa licenza. Le release di GitHub allegano anche il sorgente.
- **VST3**: è l'unico formato che si consegna, per Mac e Windows (scelta dell'utente:
  Reaper).
- **CLAP**: resta nel codice e nella CI, ma non si consegna. Il plugin passa
  `clap-validator` 0.4.1 tranne due test sullo stato (`state-invalid-random` e
  `state-reproducibility-*`). Sono limiti di nih-plug alla revisione fissata:
  dopo il caricamento non chiede all'host di rileggere i parametri, e uno stato
  corrotto lo fa allocare troppa memoria. Un progetto Reaper salvato dal plugin
  non li incontra.
- **AU** (Logic, GarageBand): non supportato direttamente; si può aggiungere con
  `clap-wrapper` in un secondo momento.

## Rilasci e sito

Si pubblicano solo versioni numerate, mai ogni merge su `main`: per provare `main` (o una PR)
sul Mac si compila con `packaging/macos/install.sh`, come prima.

**Versione e novità.** La versione è quella del workspace in `Cargo.toml` (la legge
`packaging/version.sh`); il plugin la dichiara all'host. `CHANGELOG.md` ha una sezione
`## X.Y.Z` per versione, per chi suona, in inglese e poi in italiano (`### English`,
`### Italiano`); `packaging/release-notes.sh` la estrae. La CI fallisce se manca la sezione
della versione corrente, così non si alza la versione senza scrivere le novità.

**Pubblicare.** Una PR alza `version` e aggiunge la sezione al changelog; dopo il merge,
**Actions › Release › Run workflow** su `main` (`.github/workflows/release.yml`):

1. controlla di essere su `main`, che il tag `vX.Y.Z` non esista e che ci siano le note;
2. chiama `macos.yml` e `windows.yml`, che compilano, validano con il validatore Steinberg
   e provano ad avviare l'app;
3. crea la release `vX.Y.Z` con il tag, le note del changelog e due file dal nome fisso:
   `Oxidize-Amps-macOS.zip` e `Oxidize-Amps-Windows.zip`.

Nomi fissi perché il sito scarica sempre da `releases/latest/download/<nome>`.

**Pre-release.** Per una versione di prova si mette in `Cargo.toml` una versione con un
suffisso (`0.3.0-beta.1`, `0.3.0-rc.1`), con la sua sezione `## 0.3.0-beta.1` nel changelog, e
si lancia Release con la casella **Pre-release**. Il workflow rifiuta un suffisso senza la
casella e la casella senza suffisso. GitHub la segna come pre-release: `releases/latest`, e
quindi il sito e `install.sh --release`, restano sull'ultima versione stabile; la pre-release si
scarica dalla pagina Releases. Se i runner macOS di GitHub non partono (il job resta in coda e
viene annullato), una pre-release si può pubblicare con la casella **Windows only**: niente
build Mac, solo lo zip Windows e una riga nelle note che rimanda a `install.sh` su main. Una
versione stabile esce sempre per tutti e due i sistemi. Per una build senza release basta lanciare a mano i workflow
macOS o Windows su un branch e scaricare gli artifact.

**Pacchetti.** Mac: la cartella `Oxidize Amps` con `Oxidize Amps.vst3`, `Oxidize Amps.app` (universali, firma
ad hoc), `install.sh` e `Install Oxidize Amps.command`, che lancia `install.sh --bundles` sulla
cartella: installa, toglie la quarantena, rifirma se serve e scarica gli IR. Windows: la
cartella `Oxidize Amps` con `Oxidize Amps.vst3` (x86_64), `Oxidize Amps.exe` (senza console) e le
istruzioni. Tutti e due hanno `README.txt` (inglese), `LEGGIMI.txt` (italiano),
`LICENSE.txt` e `VERSIONE`. Gli IR non entrano mai nei pacchetti (licenza).

Non firmati con certificati (Apple Developer ID, Authenticode): macOS e SmartScreen
avvisano, e le istruzioni dicono come passare. Si potranno aggiungere con un account
sviluppatore Apple e un certificato Windows.

**Windows.** L'app usa WASAPI tramite cpal (niente ASIO); impostazioni in
`%APPDATA%\Amp Sim\settings.json`, IR in `%USERPROFILE%\Music\Oxidize Amps\IR`. La CI Linux
controlla che l'app compili per Windows (`x86_64-pc-windows-gnu`); il plugin si compila
solo nel workflow Windows, perché il controllo delle allocazioni di nih-plug rifiuta quel
target.

**Sito.** `site/index.html` è una pagina statica in inglese e italiano (sceglie la lingua del
browser, con un selettore EN/IT), pubblicata su GitHub Pages da `.github/workflows/pages.yml`
quando `site/` cambia su `main`: https://dbrambilla13.github.io/amp-sim/. Legge versione, data
e note dell'ultima release dall'API di GitHub, quindi una release non richiede di toccarla.
Lo screenshot `site/rack.png` viene dall'esempio `amp-ui-egui --example preview`, con
`AMP_UI_GRID='g1;5;io;o0,a0,c0,d0,r0'` e `WINIT_X11_SCALE_FACTOR=1.45` (sotto Xvfb basta
`import -window root`), ritagliato sulla catena.
`site/guide.html` è la guida per chi suona (come funziona la catena, i livelli, cosa emula ogni
stile, in termini generici senza marchi): si aggiorna nella stessa PR di ogni cambiamento che
si vede o si sente. Le due pagine condividono `style.css` e `lang.js`.

## Piano

1. ✅ Workspace, interfaccia `Amp`/`Controls`, CLI, plugin, CI; VST3 per Mac.
2. ✅ Sovracampionamento (4×, filtri a latenza minima) e convoluzione IR nella CLI.
3. ✅ Stadio a triodo con corrente di griglia e bias shift, validato con ngspice;
   DI vere e chitarra sintetica per l'ascolto.
4. ✅ Tone stack FMV (valori Fender e Marshall) e Top Boost, con la mappatura dei
   controlli comuni.
5. ✅ Cathode follower e catena del preamplificatore per i tre archetipi.
6. ✅ Inverter di fase, finale push-pull, controreazione e presence.
7. ✅ Alimentazione con sag e carico di altoparlante; solutore robusto e
   limitato per il real time; livelli tarati a ore 12 e parametro Input.
8. Calibrazione dei tre archetipi all'ascolto (tutto a ore 12 = tipico) e
   misura del costo di CPU.
9. ✅ Interfaccia grafica del plugin (egui): stili e un cursore per controllo.
10. ✅ App standalone per Mac (`amp-sim-app`, `Oxidize Amps.app` dalla CI), con il suo
    pannello di configurazione audio.
11. ✅ Cassa nel plugin e nell'app: IR scelto da una cartella, convoluzione senza
    latenza; scelta dell'ingresso della scheda (Input 1 o 2).
12. ✅ Rack del plugin: 5 slot (pedale, ampli come testata, cassa), vista catena e
    zoom sul modulo, facce schematiche con i controlli dei pannelli originali;
    interfaccia come dati in `amp-ui`, disegno in `amp-ui-egui`.
13. ✅ La stessa finestra a rack nell'app standalone (con tutti e sei gli stili e il
    rack salvato in `settings.json`).
14. Volume I e II del British Crunch.
