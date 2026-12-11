# 021/G1 : harmonie de `gmd_funk` et `gmd_blues_shuffle` (grilles qui bougent, forme et vamps)

Tâche G1 de la phase 021 (premier lot « autres styles », reprise après un arrêt de l'API). Branche `feat/021-harmonie-funk-blues`, base `main` `0d52986`, `TUNING_VERSION` **42**. Labo : branche `wquintal/021-g1-funk-blues`, poussée, rebasée sur le `main` du labo `330c87d` (références remesurées avec la grosse caisse GM 35 et le tom GM 41, R1) ; les mesures de batterie et de mise en place ci-dessous sont celles d'après ce correctif ; l'harmonie n'en dépend pas. Mécanisme moteur : `h2-harmonie.md` (étiquettes d'harmonie, tirage par chorus), **aucun changement de code moteur**. Boucle : `boucle-evaluation.md`. Aucune décision de batterie dans cette tâche.

## Le problème

| | funk (`main`) | blues (`main`) |
|---|---|---|
| Grilles | 5 boucles de seize mesures, **une** tirée (et un cycle de quatre tirages `tour_variants`) | 5 boucles de douze mesures, **une** tirée par air, rejouée à chaque chorus |
| Mesuré (labo, 16 graines × 48 mesures) | 0,31 changement d'accord par mesure, 2,5 accords distincts sur 16 mesures, 74 % de fenêtres en vamp, 66 % d'accords de dominante, 0,16 de dominantes secondaires | 0,75 changement par mesure, 3 accords distincts sur 16 et sur 32 mesures, 6 % de pièces mineures, répétition à 16 mesures 0,47 |
| Écart d'harmonie du labo (avant) | 2,32 | 1,90 (référence LMD, accords inférés) |

## Sources cherchées (principe VII : statistiques seules)

| Source | Verdict |
|---|---|
| **WJazzD**, gabarit « Blues » (champ natif `composition_info.template`, 51 compositions 4/4 `A12`, 389 chorus ; 94 solos) et `rhythmfeel = FUNK` (16 solos) | **Retenue** : accords annotés au temps (ODbL + DbCL). Blues de jazz et jazz-funk : la forme et les accords, pas le shuffle |
| **Chordonomicon** (blues, chicago, texas, electric, jazz blues, funk) | Déjà dans le labo : événements sans durée, accords répétés fusionnés, étiquette = genre de l'**artiste**. Mesuré en plus (section par section) : 14,5 % des sections de `funk` ont ≤ 2 accords distincts, contre 11 % pour soul et rock et 7 % pour pop : l'étiquette sépare à peine |
| **Open Music Theory**, « Blues Harmony » (CC BY-SA 4.0) | Règle de métier citée : forme de base, changement rapide, retournement, blues de seize mesures, blues mineur (`ii-V` ou `bVI-V` à la place de `V-IV-I`), blues de jazz |
| McGill **Billboard** 2.0 (CC0, accords au temps) | **Écartée** : aucune étiquette de genre. Étiqueter par l'artiste (MusicBrainz) est refusé par `musicbrainz.org/robots.txt` (`Disallow: /ws`) : non fait |
| Katz, *Harmonic Syntax of the Twelve-Bar Blues Form* (Music Perception 2017, corpus du Real Book) | **Inaccessible** (HTTP 403 du dépôt, pas de contournement) |
| Forum iReal Pro | Interdit aux robots : non utilisé |

## Défauts de la mesure, pas du profil

1. **Blues : la référence était LMD** (26 pièces, accords **inférés** de MIDI d'amateurs). LMD lit les septièmes en triades : septièmes 46 %, dominantes 18 %, dominantes secondaires 3 %. Sur les accords **annotés** de WJazzD « Blues » : **90 %, 73 % et 22 %**, que le moteur donnait déjà (100 %, 93 %, 23 %). Trois écarts du profil à LMD (2,7, 4,0, 4,0 sur 4) étaient un défaut de la mesure ; le profil n'est pas touché pour eux. WJazzD « Blues » devient la référence du palier « direct, annoté » (nouveau collecteur `harmony_sources.collect_wjazzd_blues`, source séparée `wjazzd:blues`) ; LMD reste dans le fichier. **L'écart d'harmonie du moteur de `main` passe ainsi de 1,90 à 0,76 sans toucher au profil** : c'est l'étalon « avant » de la suite.
2. **Funk : la part de vamp se lit mal.** Le vamp (≤ 2 accords sur huit mesures) est une forme du funk ; il n'est pas retiré, il est pesé : 0,37 (LMD), 0,49 (RWC), 0,21 (PDMX), **0,68 (WJazzD FUNK, annoté)**, 0,10 (Chordonomicon, qui fusionne les répétitions). Un vamp à deux accords peut alterner à la mesure : WJazzD FUNK a 68 % de fenêtres en vamp **et** 1,0 changement d'accord par mesure (`Im-bIII`, `I7-IV7`, `Im-IVm`, `I-bVII`). Le moteur de `main` en avait 74 % avec 0,31 changement : des vamps lents, qui ne bougent pas.
3. Septièmes et dominantes du funk (moteur 0,90 / 0,51 contre 0,55 / 0,18) : les MIDI inférés lisent `I9` et `IV9` en triades (biais publié, labo § 4) ; WJazzD FUNK est du jazz-funk à accords suspendus ; `I9` comme tonique est un accord de dominante par construction. Écart gardé, non corrigé dans le profil (trois boucles en triades majeures, 47 % d'accords majeurs sans septième dans Chordonomicon FUNK, le réduisent).

## Mesures du labo ajoutées

- `make harmony-formes` (`harmony_formes.py`) : traits de forme de douze mesures de WJazzD « Blues », une voix par composition, tonique lue dans `solo_info.key` (`references/styles/harmonie/formes_blues.json`, tests `tests/test_harmony_formes.py`).
- `harmony_report engine --only … --variant profil:groupe=nom` : mesure d'une variante imposée comme un sous-style (`moteur/gmd_funk__vamp.json`…).
- README harmonie § 6 : références de blues, formes, vamps du funk, sources cherchées.

| Trait de forme (WJazzD, 51 compositions) | part |
|---|---:|
| mesure 2 sur le IV (changement rapide) | 0,73 |
| mesure 8 qui bouge (`IIIm7-VI7`, `VI7`, `ii-V`) | 0,65 |
| `IIm7` à la mesure 9 (`ii-V` jazz) | 0,56 ; `V7` puis `IV7` (forme de base) 0,10 |
| un `V` ou un `II` à la mesure 12 (retournement) | 0,71 ; `IIm7-V7` en deux accords 0,32 |
| mesure 4 qui bouge | 0,11 |
| tonique mineure | 0,08 |

## Données (`specs/021-sous-styles/g1/construire.py`, idempotent, marqueurs `# g1:début` / `# g1:fin`)

Les boucles de `[harmony.parts.<partie>]` sont écrites par le générateur ; le groupe de session `grille` (`exposed = ["grille"]`) règle `harmony = [{ tag, weight }]`. Chaque chorus tire sa boucle sous les étiquettes de la variante (H2). La grille de l'utilisateur (training) reste prioritaire (aucune étiquette sur la sienne).

| Profil | Boucles | Variantes `grille` (poids) |
|---|---|---|
| `gmd_funk` (16 mesures) | 17 : `vamp_un` 2, `vamp` 6 (alternance à la mesure ou aux deux mesures), `pont` 3 (vamp puis `IV`, `bVI`, `V7`), `mobile` 6 (un accord par mesure, dont deux en triades, et une forme de huit mesures) | `vamp` 3 (étiquettes `vamp` 5, `vamp_un` 1, `pont` 1), `pont` 3 (`pont` 4, `vamp` 1), `mobile` 4 (`mobile` 4, `pont` 1) |
| `gmd_blues_shuffle` (12 mesures) | 11 : `basique` 2, `changement_rapide` 2, `jazz` 3 (`IIIm7-VI7`, `IIm7 V7`, `IIm7-V7`), `mineur` 4 (`bVI7` ou `IIm7b5`, qui se pose, changement rapide) | `classique` 5, `jazz` 3, `mineur` 2 |

**Mesuré** : formes du blues (tableau ci-dessus), suites du funk (`I-IV`, `IV-I`, `I-V`, `Im-bIII`, `Im-IVm`, `I-IV-I-V` : labo, README § 2 et 6), parts de vamp, 47 % d'accords majeurs sans septième dans Chordonomicon FUNK. **Règle de métier** (aucune source ne le donne ; décisions conservatrices) : poids des boucles et des variantes, pont sur le `IV` ou le `bVI`, un vamp à un accord sur 18 (LMD n'a aucune pièce entièrement en vamp), poids du mineur entre les 8 % de WJazzD et les 14 à 28 % de Chordonomicon, forme de jazz minoritaire (3 sur 10) sous un profil de shuffle. Pas de blues de huit ou de seize mesures : la partie `Blues` fait douze mesures (limite du moteur, non changée).

## Mesures : moteur ↔ référence (16 graines × 48 mesures, grille du profil)

Funk (référence : médiane de LMD, PDMX, RWC ; entre parenthèses WJazzD FUNK, annoté) :

| Mesure | `main` | G1 | Référence |
|---|---:|---:|---:|
| changements d'accord par mesure | 0,31 | 0,83 | 1,51 (1,00) |
| accords distincts sur 16 / 32 mesures | 2,5 / 3 | 3 / 5 | 4,11 / 5,67 |
| fenêtres de 8 mesures en vamp | 0,74 | 0,50 | 0,37 (0,68) |
| septièmes / dominantes | 1,00 / 0,66 | 0,90 / 0,51 | 0,55 / 0,18 |
| dominantes secondaires | 0,16 | 0,06 | 0,02 |
| pièces mineures | 0,69 | 0,62 | 0,50 |
| répétition à 8 mesures | 0,70 | 0,56 | 0,44 |
| **écart d'harmonie moyen** | **2,32** | **1,32** | |

Blues (référence : WJazzD « Blues », annoté) :

| Mesure | `main` | G1 | WJazzD blues |
|---|---:|---:|---:|
| changements d'accord par mesure | 0,75 | 0,66 | 0,83 |
| accords distincts sur 16 / 32 mesures | 3 / 3 | 4,2 / 4 | 5 / 5 |
| fenêtres de 8 mesures en vamp | 0,21 | 0,25 | 0,19 |
| pièces mineures | 0,06 | 0,19 | 0,09 |
| répétition à 8 / 16 mesures | 0,45 / 0,47 | 0,43 / 0,45 | 0,34 / 0,37 |
| **écart d'harmonie moyen** | **0,76** | **0,66** | |

Par variante (mêmes mesures, labo `moteur/gmd_*__*.json`) : funk `vamp` 0,95 de fenêtres en vamp, `pont` 0,68, `mobile` 0,05 ; blues `jazz` 0,85 changement par mesure, 5 accords distincts, répétition 0,35 / 0,38 (WJazzD : 0,83, 5, 0,34 / 0,37), `classique` 0,62 / 3 / 0,51, `mineur` 0,56 / 4.

## Acceptation (`make style-check PROFILE=… ALL_EXPOSED=1`, références du labo `330c87d`)

**PASSE** pour les deux profils, aux deux tailles d'échantillon (candidat : cette branche, TUNING 42 ; base : `main` `0d52986`, TUNING 41 ; grille du profil et grille de l'utilisateur ; aucune cible L4 pour ces profils). La grille de l'utilisateur est **identique à 0,000 près partout**.

**Qualification du bruit.** À 16 graines × 48 mesures (`L3_SEEDS`/`L3_BARS` par défaut), deux lois identiques s'écartent de ±0,08 par couche (G3) et 48 mesures ne couvrent que le premier chorus d'un arc de quatre : ce tableau est indicatif. Verdict retenu : 64 graines × la durée d'un air complet du profil, soit l'arc `orchestre` (1 + 2 + 1 chorus, plus le chorus de la chute) = 5 chorus : **80 mesures** pour le funk (seize mesures), **60 mesures** pour le blues (douze). La batterie et la mise en place ne bougent pas (delta 0,000 aux deux tailles) ; les écarts de basse et de comping, ≤ 0,016 à 64 graines, sont des gains.

L3, grille du profil, **64 graines × air complet** (verdict) :

| Profil | Couche | avant | après | delta |
|---|---|---:|---:|---:|
| `gmd_funk` (80 mesures) | basse | 1,419 | 1,404 | −0,015 |
| | comping | 1,284 | 1,269 | −0,016 |
| | batterie | 1,391 | 1,391 | 0,000 |
| | mise en place, tempo, swing | 0,782 | 0,782 | 0,000 |
| | **harmonie** | **2,071** | **1,594** | **−0,477** |
| `gmd_blues_shuffle` (60 mesures) | basse | 1,260 | 1,257 | −0,003 |
| | comping | 1,281 | 1,269 | −0,012 |
| | batterie | 1,368 | 1,368 | 0,000 |
| | mise en place, tempo, swing | 0,475 | 0,475 | 0,000 |
| | **harmonie** | **0,755** | **0,683** | **−0,071** |

L3, grille du profil, **16 graines × 48 mesures** (indicatif, bruyant ; aucune couche ne se dégrade de plus de 0,05, maximum +0,009) :

| Profil | Couche | avant | après | delta |
|---|---|---:|---:|---:|
| `gmd_funk` | basse | 1,451 | 1,443 | −0,009 |
| | comping | 1,274 | 1,265 | −0,008 |
| | batterie | 1,383 | 1,383 | 0,000 |
| | mise en place, tempo, swing | 0,778 | 0,778 | 0,000 |
| | **harmonie** | **2,231** | **1,588** | **−0,643** |
| `gmd_blues_shuffle` | basse | 1,310 | 1,309 | −0,001 |
| | comping | 1,244 | 1,252 | +0,009 |
| | batterie | 1,490 | 1,490 | 0,000 |
| | mise en place, tempo, swing | 0,448 | 0,448 | 0,000 |
| | **harmonie** | **0,685** | **0,611** | **−0,074** |

Les distances de batterie et de mise en place sont celles des références remesurées (correctif GM 35/41, R1) ; elles sont identiques avant et après, la tâche ne touche pas à la batterie.

Limites de `ALL_EXPOSED=1` : il n'enchaîne que les sous-styles connus de la banque ou du juge ; le groupe `grille` n'en est pas un (aucune référence propre à une variante : les sources ne séparent ni les vamps ni les blues mineurs d'un shuffle), donc seul le profil sans variante est vérifié. Les variantes sont mesurées une à une par `harmony_report engine --variant` (tableau ci-dessus). Pas de cible du juge L4 (`references/judge/`) pour le funk ni le blues : aucune écoute automatique de ces profils.

## Contrat (tests)

- `gmd_blues_shuffle_profile_tests.rs` : onze boucles écrites en clair (degré, tierce, durée), changements par mesure (deux accords dans les mesures à ii-V), basse qui prend le prochain changement de la mesure.
- `gmd_funk_neworleans_profile_tests.rs` : treize grilles distinctes ; le cycle de quatre tirages ne vaut plus que sans étiquettes (`gmd_neworleans_funk_secondline`).
- `gmd_grilles_funk_blues_tests.rs` (nouveau) : `exposed = ["grille"]`, chaque variante nomme des étiquettes ; blues `classique` (accords I, IV, V, tierce majeure), `jazz` (`IIm` à la mesure 9), `mineur` (tierce mineure) ; funk `vamp` et `pont` (jamais plus de deux accords sur huit mesures), `mobile` (au moins trois sur la plupart des chorus) ; la grille change d'un chorus au suivant.

## Décisions conservatrices (propriétaire absent)

1. Le groupe `grille` est **exposé** (`exposed`) : training peut proposer « vamp / pont / mobile » et « classique / jazz / mineur ». Ne rien exposer ôterait le contrôle sans rien simplifier ; un hôte qui ne lit pas `exposed` n'est pas touché.
2. `tour_variants = 4` du funk est gardé (il joue sans étiquettes : grille de l'hôte) ; `gmd_neworleans_funk_secondline` n'est pas touché.
3. WJazzD « Blues » est un `reference` annoté, pas un proxy : le champ `template` est natif et le profil mesure déjà sa basse sur ce groupe (README). Sa limite (jazz, pas shuffle) est écrite dans le fichier et le README du labo.
4. Aucune correction du biais d'inférence n'est inventée ; les écarts de septièmes et de dominantes du funk sont documentés, pas « corrigés ».
5. Le README harmonie du labo est régénéré (`harmony_report readme`) : l'échelle de l'écart (écart type entre styles) bouge d'un centième pour d'autres styles parce que la référence du blues a changé ; l'orchestrateur le verra comme un conflit de fichier généré avec les autres tâches du lot : le régénérer après fusion.

## À écouter

`harmonium://open?profile=<worktree>/profiles/gmd_funk&seed=<n>` et `…/gmd_blues_shuffle&seed=<n>` : la grille doit changer d'un chorus au suivant (cinq chorus par air) ; imposer `grille` = `vamp`, `pont`, `mobile` (funk) ou `classique`, `jazz`, `mineur` (blues) dans le studio ou le REPL (`variant grille <nom>`). À trancher à l'oreille : les poids de la variante `jazz` sous un shuffle, la part de vamp à un accord, le pont `bVI` du funk.
