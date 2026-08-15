# Recette d'écoute — W1 (T033)

Le critère d'arrêt du workstream, hérité de `STRATEGY_2026.md` : **sur un
blues, peut-on suivre les changements d'accord à l'oreille sans regarder
l'écran ?**

Ce document consigne ce qui est vérifiable objectivement. **Le jugement
d'oreille lui-même reste à porter par un humain** — un agent peut mesurer le
signal, il ne peut pas dire s'il sonne juste. C'est la case qui reste ouverte.

## Rendu de référence

```bash
cd harmonium
cargo run -p harmonium-cli -- -s web/static/test.sf2 --export -d 40 \
  --record-wav /tmp/w1_final.wav \
  --record-midi /tmp/w1_final.mid \
  --record-musicxml /tmp/w1_final.musicxml
```

40 s, 20 mesures à 120 BPM, swing medium (les `CompingParams` par défaut),
soundfont de test du repo.

Pour la session interactive (le `set chord_chart` a été ajouté au CLI par ce
workstream — le Composer l'avait déjà, la commande n'était pas exposée) :

```bash
cargo run -p harmonium-cli -- -s web/static/test.sf2
> set harmony_mode chart
> set chord_chart Bb7 Eb7 F7      # blues en Si♭
```

`harmony_measures_per_chord` vaut 2 par défaut : le cycle Bb7 → Eb7 → F7
change donc **toutes les 2 mesures** (Bb7|Eb7|F7 sur 6, puis recommence — une
grille de blues simplifiée, suffisante pour l'exercice d'oreille).

## Ce qui a été mesuré sur ce rendu

| Critère de `quickstart.md` | Mesure |
|---|---|
| Frappes irrégulières, pas systématiquement sur la mélodie | recouvrement avec les steps de lead : **7,7 %** (SC-001 exige < 50 %) |
| Mesures entièrement muettes de temps en temps | **6 mesures sur 20** sans aucune frappe |
| Anticipations sur le « et du 4 » prolongées sur le temps 1 | **3 mesures** portent l'anticipation, tenues par-dessus la barre |
| Le rythme ne se répète pas | **14 motifs distincts** sur 20 mesures |
| Densité | 1,86 frappe par mesure sonnante (référence 2,5, abaissée par la réponse à une mélodie dense — comportement voulu, FR-007) |

Vérification acoustique sur le WAV, registre médian (do4–si4), énergie de
Goertzel :

- mesure comping : **33 026**
- mesure muette : **16 473**

Le piano est donc audiblement présent et audiblement absent — le routage du
canal 4 et la mise en sourdine fonctionnent au niveau du signal, pas seulement
au niveau du snapshot.

## Exports

- **MIDI** — 5ᵉ piste sur le canal 4. Une liaison Charleston y est **une seule
  note tenue** par-dessus la barre, pas deux notes réattaquées (test
  `charleston_tie_is_one_sustained_midi_note`).
- **MusicXML (timeline)** — portée d'accords P4, `<chord/>` pour les
  voicings simultanés, `<tie>` + `<tied>` pour la liaison.
- **MusicXML (recorder, `--record-musicxml`)** — partie P4 ajoutée. Cet
  exportateur-là reconstruit les notes depuis les évènements et tronque à la
  barre : la liaison y est **raccourcie**, pas notée. Limite connue de ce
  chemin hérité, hors périmètre des tâches de W1.

## Ce qui ne se vérifie pas ici

L'authenticité du comping mesurée par `harmonium_lab` : la métrique n'existe
pas (research R7). C'est une spec à écrire dans ce repo-là.
