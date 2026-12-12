# DI per i test d'ascolto

Registrazioni di chitarra "pulita", presa direttamente senza amplificatore. La cartella è
ignorata da git, tranne questo file e `fetch.sh`. Convenzione di livello: un campione di 1,0 è
1 V all'ingresso dell'amplificatore (`amp_core::FULL_SCALE_VOLTS`). Se una registrazione è
più bassa o più alta di una chitarra vera, correggi con `--input-gain-db`.

## Registrazioni vere

`di/fetch.sh` scarica le registrazioni di due dataset.

### Guitar-TECHS (CC BY 4.0)

Dodici estratti musicali suonati da un chitarrista professionista, dal dataset
Guitar-TECHS (Pedroza, Abreu, Corey, Roman, ICASSP 2025,
[Zenodo 14963133](https://zenodo.org/records/14963133), licenza CC BY 4.0). Per ogni
estratto ci sono due file, presi nello stesso momento:

| File | Che cos'è |
| --- | --- |
| `gtechs-NN.wav` | DI: 48 kHz, 24 bit, mono duplicato su due canali, picchi tra −19 e −5 dBFS |
| `gtechs-NN-amp.wav` | microfono su un amplificatore vero, utile come riferimento d'ascolto |

Durate da 21 s a 72 s, circa 8 minuti in tutto. I due segnali possono essere sfasati fino
a 100 ms. I picchi stanno sotto quelli di una chitarra vera (0,5–1 V): parti da
`--input-gain-db 6`.

```sh
cargo run --release -p amp-cli -- render di/gtechs-09.wav out.wav --archetype crunch --input-gain-db 6 --cab
```

### Alec Wright (GPL-3.0)

Due file del dataset di Alec Wright (DAFx 2019), che sta in un
repository GPL-3.0. Sono mono, 44,1 kHz, 16 bit, con picchi a circa −5 dBFS. Il modello di
chitarra non è indicato.

| File | Durata | Chitarra |
| --- | --- | --- |
| `wright-a.wav` | 60 s | da 35 s a 58 s (prima c'è un basso) |
| `wright-b.wav` | 51 s | da 0 a 49 s |

```sh
cargo run --release -p amp-cli -- render di/wright-a.wav out.wav --start 35 --end 58 --gain 6 --cab
```

## Chitarra sintetica

`amp-cli synth` genera circa 22 s di frase di prova: note singole dal piano al forte, un
accordo di Mi dal piano al forte, un riff di power chord, un arpeggio e un accordo finale.
Le due versioni hanno lo stesso modello di corda e cambiano solo il pickup.

| Pickup | Posizione di default | Risonanza | Picco |
| --- | --- | --- | --- |
| `--pickup single` (stile Strato) | manico | ~4,2 kHz | 0,5 V |
| `--pickup humbucker` (stile Les Paul) | ponte | ~3,0 kHz | 1,0 V |

```sh
cargo run --release -p amp-cli -- synth di/strat.wav --pickup single
cargo run --release -p amp-cli -- synth di/lespaul.wav --pickup humbucker
```

## Le tue DI

Mettile qui: `di/*.wav` resta fuori da git. Annota qui sotto la chitarra, il pickup e
l'interfaccia, e il guadagno se lo conosci.
