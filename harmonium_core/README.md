# Harmonium Core

`harmonium_core` contient la génération pure et déterministe, sans I/O audio.
Le moteur utilise exclusivement un `StyleProfile` validé ; le profil embarqué
par défaut est `reel_quebecois` (230 BPM à la noire, 2/2, pulse à la blanche).

## Architecture

```mermaid
graph TD
    Profile[StyleProfile TOML validé] --> Gen[TuneGenerator]
    Emotions[EngineParams] --> Mapper[EmotionMapper + dynamics du profil]
    Mapper --> Params[MusicalParams]
    Params --> Gen
    Gen --> Measures[Measure + MeasureSnapshot]
    Measures --> Host[harmonium_host playback]
    Measures --> Export[Export MIDI / MusicXML de timeline]
```

Un profil définit la grille, la pulse, la forme, les cellules, l'harmonie,
l'accompagnement, la percussion, l'instrumentarium et les courbes émotionnelles.
`TuningParams` ne contient que ce profil ; ses anciens réglages autonomes et les
overlays ne font pas partie du schéma. `TUNING_VERSION = 12` ajoute les secondes
fins de reprise aux rôles de phrase et cadences probabilistes ; les goldens sont
régénérés. Les rôles fixes d'origine, sans `second_ending`, reproduisent le
contrat de notes antérieur sans second chemin, à la version courante des tirages.
`TUNING_VERSION = 19` ajoute les sets : un bloc de tirages (longueur du set, tonalité de chaque
air) pris avant l'air 1 de chaque set (`set.toml`, module `compose::set`).
`TUNING_VERSION = 23` ajoute l'identité complète de l'accord au `MeasureSnapshot` et à
`chord_changes` (fondamentale et basse absolues, qualité typée en texte de suffixe,
extensions, notes de l'accord) ; les notes ne changent pas. Contrat décrit dans
`profiles/README.md`, « Identité d'accord publiée dans le snapshot ».
`TUNING_VERSION = 24` : `rewrite_functional` rend basse et accords par les mêmes voix que
`loop` et `melody_functional` (E5/E6) ; ses notes changent, celles des autres modèles non.
`TUNING_VERSION = 26` (S0) : la graine de l'accompagnement (comping, marche et notes de passage de
la basse, motifs de basse) est tirée une fois par air dans le RNG de session, après la mélodie,
l'intro et le matériel, au lieu d'être dérivée de la mélodie écrite ; tout profil dont
l'accompagnement tire au sort change de notes d'accompagnement, la mélodie et les ornements du
premier air non (`specs/019-bibliotheque-accompagnements/s0-graine-accompagnement.md`).
`TUNING_VERSION = 35` (E16) : une mesure d'intro (vamp) ou de clôture qui joue la piste `Chords`
publie l'accord joué (qualité, notes de l'accord, gammes si le profil les demande) comme une
mesure de forme, au lieu de la seule tonique sans qualité ; sans piste `Chords`, le contexte de la
tonique reste. Les notes ne changent pas.
`TUNING_VERSION = 36` (E18) : la vélocité des accords ne baisse plus au-delà de la Normale sur les 14
profils dont la courbe retombait (9 traditionnels, `isaac_*`, `nt_desert`) ; le niveau de batterie
de l'arc ou de la session est relatif au réglage de l'hôte ; un niveau qui rendrait la mesure à
l'identique du niveau inférieur fait sonner le coup probabiliste le plus probable du pattern
(`specs/019-bibliotheque-accompagnements/e18-energie-batterie.md`).
`TUNING_VERSION = 47` (021, intégration du lot 1) : une seule rupture pour cinq branches (les versions 42 à 46 n'ont existé que sur
elles). G1 (42) : `gmd_funk` et `gmd_blues_shuffle` jouent une banque de boucles d'accords étiquetées, une boucle tirée à chaque chorus
sous les étiquettes du nouveau groupe de session `grille` (`specs/021-sous-styles/g1-harmonie-funk-blues.md`). G2 (43) : `gmd_latin_brazilian_bossa`
en deux sous-styles, `bossa` et `slow_bossa` (`g2-bossa.md`). G3 (44) : `wjazzd_swing` en quatre sous-styles, `slow`, `medium`, `medium_up`, `up_tempo`
(`g3-swing.md`). G4 (45) : `gmd_reggae` en trois sous-styles, `one_drop`, `rockers`, `steppers` (`g4-reggae.md`). R2 (46) : voir la ligne suivante.
Le champ de variante de session `updated` (date `AAAA-MM-JJ` de dernière modification, validée au chargement) est ajouté : donnée de provenance
pour l'hôte, sans effet sur la musique ni sur les snapshots.
`TUNING_VERSION = 46` (021, R2) : la batterie de `gmd_country` (tous les sous-styles ; le `train_beat` rejoue la grosse caisse des styles
« Train Beat ») et le kit de `gmd_afrocuban` (`cha_cha`, `bolero`, `mambo`, `songo`) sont refaits sur les références remesurées avec la grosse
caisse GM 35 et le tom GM 41 ; les autres profils gardent leurs notes (`specs/021-sous-styles/r2-reprises-batterie.md`).
`TUNING_VERSION = 41` (021, H2) : `gmd_afrocuban` joue une banque de boucles d'accords par sous-style, une boucle tirée à chaque chorus
(étiquettes d'harmonie `tag` / `harmony`, `profiles/README.md`) ; les autres profils gardent leurs notes (le 40 est le train beat, plus bas).
`TUNING_VERSION = 40` (021, P4) : le sous-style `train_beat` de `gmd_country` change (batterie : caisse claire en croches ou
doubles croches, niveau mesuré, sans grosse caisse, coups fantômes au niveau 2 seulement ; comping) ; les autres sous-styles et les autres
profils gardent leurs notes (`specs/021-sous-styles/p4-train-beat.md`).
`TUNING_VERSION = 39` (021, P3) : le mambo de `gmd_afrocuban` (kit, basse, comping, maracas et timbale) change ;
les autres sous-styles et les autres profils gardent leurs notes (`specs/021-sous-styles/p3-mambo.md`).
`TUNING_VERSION = 38` (021, P2) : la percussion latine du `son` et du `songo` de `gmd_afrocuban` (conga, cloche, güiro, bongo,
niveau) et leur kit changent ; les autres sous-styles et les autres profils gardent leurs notes
(`specs/021-sous-styles/p2-percussions-latines.md`).
`TUNING_VERSION = 37` (021, une seule rupture pour la phase) : `gmd_afrocuban`
joue cinq sous-styles (`son`, `cha_cha`, `bolero`, `mambo`, `songo`) et une clave imposable, groupes de
session exposés (`session.exposed`) et couplés par `when` (P1) ; nouveau profil `gmd_country` (N1) ;
données de douze profils rapprochées des mesures du labo (Q1 et Q2 : vélocités de batterie par voix,
basse du bossa, crash du rock, comping du reggae et de la soul, voicings, registre de la basse)
(`specs/021-sous-styles/`).

## Modules

- `style_profile` : chargeur TOML validé ; un seul décodeur multi-fichiers pour les profils
  embarqués (fichiers d'origine inclus par `build.rs`), les dossiers (`load`) et la mémoire
  (`from_files`) ; erreurs situées par fichier et ligne.
- `compose` : réalisation des cellules et des reprises, harmonisation,
  accompagnement (basse : coups, motifs, marche ; accords : voicings serrés, notes guides, sans
  fondamentale, drop 2, comping), percussions, arrangement, intros et dynamique.
- `models` : sélection du modèle harmonique depuis `[harmony]` ;
  `melody_functional` et `rewrite_functional` (grammaire Steedman à état local).
- `theory` : accords, `PitchClass`, conduite des voix et Lydian Chromatic Concept.
- `algo` : Bjorklund euclidien et interface d'aléa injecté.
- `timeline` : mesures, notes et pistes `Melody`, `Chords`, `Bass`, `PercussionLow`, `PercussionHigh`,
  writehead/playhead, exports MIDI et MusicXML depuis les mesures.
- `mapper` : applique les quatre émotions aux courbes `[dynamics]` du profil actif.
- `events`, `command`, `report`, `params` : contrats avec le host et le rendu.
  `AudioRecordFormat` ne contient que WAV/MIDI ; MusicXML est une partition de mesures.

## Utilisation

```rust
use harmonium_core::{EmotionMapper, EngineParams, MusicalParams, StyleProfile};

let profile = StyleProfile::builtin();
let mut params = MusicalParams::default();
let emotions = EngineParams { arousal: 0.8, valence: 0.5, ..Default::default() };
EmotionMapper::new().apply_dynamics(
    &emotions, &profile.dynamics, profile.meter.default_bpm, &mut params,
);
```

Le host instancie `TuneGenerator` directement : aucun sélecteur de générateur.
Pour changer de style, installer un profil avec `MusicComposer::set_profile`
ou `set_profile_id`. Voir `profiles/README.md` pour le format des données.
La fixture `tests/fixtures/profiles/jazz_test` est synthétique, hors distribution,
et ne constitue pas un style jazz validé à l'écoute.
