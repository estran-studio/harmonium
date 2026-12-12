# G4 — Sous-styles du reggae : `one_drop`, `rockers`, `steppers` (`gmd_reggae`)

**Statut** : branche `feat/021-reggae` (base `main` `0d52986`), `TUNING_VERSION` **45** (réservé à la tâche). **Écoute de William en attente** : rien n'a été joué ni ouvert
dans le studio ; tout est mesuré hors ligne, en fichiers. Boucle : [`boucle-evaluation.md`](boucle-evaluation.md) ; profil : `profiles/gmd_reggae/README.md` ;
labo : branche `wquintal/021-g4-reggae` (non poussée), `references/styles/{reggae_one_drop,reggae_rockers,reggae_steppers}.json`, `reggae-sous-styles.json`,
`reggae-motifs.json`, `src/harmonium_lab/styles/reggae_build.py`, `make reggae-measures`. Données du profil écrites par [`g4/construire.py`](g4/construire.py) (idempotent).

## 1. La référence d'abord (labo)

**Un défaut de mesure du labo, corrigé avant de toucher le profil** : `measure.drum_role` s'appuie sur la table Roland TD-11 du GMD (grosse caisse = GM 36 seulement). Les sources
General MIDI (Groove2Groove/Band-in-a-Box, Lakh, Dubroom, RWC, MidiCaps) jouent la grosse caisse en **GM 35** (Acoustic Bass Drum) ; elle comptait pour rien (« REGGAE_3 » : 57 coups de 35,
aucun kick mesuré ; c'est le « kick absent : G2G 42 %, LMD 33 % » de N1). Le tom GM 41 était aussi ignoré. Correctif isolé (commit labo `481684b`, test), repris dans `main` du labo
par l'orchestrateur, qui régénère les références de tous les styles. Les mesures ci-dessous sont celles du labo corrigé ; `reggae.json` (style entier) est régénéré
localement pour la comparaison avant/après (non versionné ici : la régénération de toute la banque est celle de l'orchestrateur).

**Aucune source n'étiquette le sous-style.** Band-in-a-Box : « Reggae 3 », « Ska », « Pop Reggae » (26 styles, 272 pièces) ; Lakh : genre ; Dubroom : « reggae/dub » ; RWC : trois
morceaux `RM-G043–045` ; GMD : `reggae`, `reggae/slow`. Pas de corpus libre de batterie reggae étiqueté (recherche web : packs de MIDI commerciaux, e-GMD = les enregistrements du GMD sur
43 kits, 0 style de plus ; seule une page de définitions, lumbeat.com, lue pour la règle ci-dessous, sans extraction de données). Le labo **lit donc le sous-style dans la grosse caisse
de chaque pièce**, comme les guides de batterie le définissent (grille droite de 16 pas, ≥ 0,5 des mesures non vides sur le temps) :

| Sous-style | Règle |
|---|---|
| `one_drop` | grosse caisse < 0,5 sur les temps 1, 2 et 4 ; grosse caisse, caisse claire ou cross-stick ≥ 0,5 sur le 3 |
| `rockers` | grosse caisse ≥ 0,5 sur les temps 1 et 3, < 0,5 sur 2 et 4 |
| `steppers` | grosse caisse ≥ 0,5 sur au moins trois temps dont le 3 (à chaque noire) |
| autre | écarté (grosse caisse sur le seul temps 1, sur 2 et 4, absente) |

| Pièces (grille droite, batterie lue) | `one_drop` | `rockers` | `steppers` | autre | écartées |
|---|---:|---:|---:|---:|---:|
| Dubroom (106) | 10 | 35 | 32 | 21 | 8 |
| Groove2Groove (272) | 4 | 88 | 6 | 66 | 108 |
| Lakh MIDI Dataset (136) | 2 | 36 | 26 | 20 | 52 |
| MidiCaps (7) | 2 | 1 | 0 | 1 | 3 |
| RWC (3) | 1 | 2 | 0 | 0 | 0 |
| GMD (4 `beat`) | 0 | 0 | 2 | 1 | 1 |

Les sources de fiabilité « juste » ou plus (≥ 3 pièces, ≥ 60 mesures) : `one_drop` Dubroom (10 pièces) et Groove2Groove (4 pièces, 2 styles) ; `rockers` Dubroom, Groove2Groove, Lakh ;
`steppers` Dubroom, Groove2Groove, Lakh (GMD : « peu », gardé : le seul jeu humain). **`roots` et `dancehall` ne sont pas séparés** : aucune source symbolique ne les étiquette,
et la grosse caisse seule ne les distingue pas d'un one drop ou d'un rockers lents ; le dembow est un motif de machine, absent des sources. Sur les grilles inférées de Dubroom, ni le
rythme harmonique (1,03 / 1,03 / 0,94 accord par mesure) ni la part de mineur (0,27 / 0,27 / 0,16) ne séparent les trois sous-styles : **aucune banque de boucles par sous-style**.

Ce que les références disent (les sources se contredisent parfois : chacune garde ses valeurs) :

| | `one_drop` | `rockers` | `steppers` |
|---|---|---|---|
| Grosse caisse (part de mesures par temps 1, 2, 3, 4) | Dubroom .08 / 0 / .95 / .02 ; G2G 0 / 0 / .94 / 0 | Dubroom .93 / 0 / .91 / .04 ; G2G .98 / 0 / .93 / 0 ; Lakh .99 / 0 / .96 / 0 | Dubroom .95 / .92 / .93 / .92 ; G2G .97 / .91 / .93 / .90 ; GMD .95 / .97 / .94 / .94 |
| Caisse claire / cross-stick | cross-stick sur le 3 (Dubroom .86, MidiCaps .94) | **Dubroom : sur le 3 (.84) ; G2G et Lakh : sur 2 et 4 (.69 à .85)** | G2G sur 2 et 4 (.91), Dubroom sur le 3 (.60), GMD éparse |
| Basse (notes par mesure ; le un joué) | 3,2 à 4,8 ; 0,75 à 0,89 | 4,7 à 5,3 ; 0,80 à 0,88 | 5,3 à 7,7 ; 0,78 à 0,86 |
| Comping (attaques par mesure, part hors temps) | 6,9 ; 0,64 (Dubroom, claviers) | 5,6 à 6,6 ; 0,65 à 0,69 | 5,2 à 10,1 ; 0,67 à 0,71 |
| Tempo médian par source (BPM, noires) | Dubroom 140, G2G 140, Lakh 80 | Dubroom 135, G2G 120, Lakh 104 | Dubroom 130, G2G 125, Lakh 120 |

La basse laisse **le temps 1 plein dans toutes les sources** (0,75 à 0,89) : le « one drop » est celui de la batterie ; la règle de métier de 019 (basse qui laisse le temps 1 vide) est abandonnée.

## 2. Ce qui est livré

| Livrable | Où |
|---|---|
| Groupe exposé `sous_style` (`one_drop` 3, `rockers` 3, `steppers` 2 : poids de métier) ; `tempo` (un par sous-style) et `arc` (4 par sous-style : `defaut`, `orchestre`, `direct`, `montee`) couplés par `when` ; 12 arcs, dont celui de `steppers` dans `arc.toml` | `session.toml`, `arc.toml` |
| 24 gabarits de basse (8 par sous-style, étiquetés) ; 31 motifs de comping et 45 phrases (niveaux `sparse`, `medium`, `dense` par sous-style) ; l'ancienne basse de métier (5 motifs) et les 11 motifs de comping de 019 sont remplacés | `profile.toml` |
| 114 patterns et 201 phrases de batterie : par source, motifs de mesure mesurés (part de mesures couvertes) et pattern probabiliste (le reste) ; relances du GMD communes | `percussion.toml` |
| `meter.min_bpm..max_bpm` 83–121 → **106–140** (défaut 102 → 124) | `profile.toml` |
| `TUNING_VERSION` 45 ; `profile_d2_main.json` : **seule l'étiquette de version change** (comparé terme à terme) | `harmonium_core/src/tuning.rs`, `harmonium_cli/tests/fixtures/` |
| Contrat des sous-styles (8 tests) ; `gmd_reggae` retiré du tableau de `gmd_styles_profile_tests.rs` (ses attendus — tempo 83–121, basse sur 0 et 7, arc à étiquettes uniques — étaient ceux de 019) | `harmonium_core/tests/gmd_reggae_sous_styles_tests.rs` |

Tempo : du **centile 10 moyen** au **plus haut tempo médian** des sources de batterie de chaque sous-style (`one_drop` 124–140, `rockers` 110–135, `steppers` 106–130). Le centile 90 est écarté :
une séquence Dubroom compte le one drop à la blanche (tempos de 168 à 190). Le tempo de la source est en noires du fichier ; **à vérifier à l'écoute** : un one drop à 124–140 est « compté à la blanche »
de ce qu'on appelle d'ordinaire 62 à 70 (hôte : `SetBpm`).

## 3. Avant / après (`make style-check PROFILE=gmd_reggae ALL_EXPOSED=1`, **PASSE**)

L3 : 16 graines × 48 mesures, grille du profil puis grille utilisateur de training. « Avant » : le profil et le CLI de `main`, contre la même banque corrigée.

| `reggae` (profil sans imposition) | basse | comping | batterie | mise en place, tempo, swing | harmonie | **moyenne** |
|---|---:|---:|---:|---:|---:|---:|
| grille du profil, avant | 1,525 | 1,682 | 1,386 | 1,039 | 1,537 | 1,434 |
| grille du profil, **après** | **1,195** | **1,598** | **1,139** | **0,788** | 1,537 | **1,251** |
| grille utilisateur, avant → après | 1,554 → 1,231 | 1,817 → 1,709 | 1,287 → 1,181 | 1,030 → 0,788 | — | 1,422 → 1,227 |

Aucune couche ne se dégrade (règle : +0,05 au plus). Harmonie inchangée (aucune banque touchée).

**Critère du plan : chaque sous-style généré plus proche de sa référence que des autres.** Distance moyenne des couches mesurées (ligne : généré ; colonne : référence) :

| généré \ référence | `one_drop` | `rockers` | `steppers` |
|---|---:|---:|---:|
| `one_drop` | **1,13** | 1,33 | 1,28 |
| `rockers` | 1,39 | **1,22** | 1,24 |
| `steppers` | 1,40 | 1,27 | **1,19** |
| sans imposition | 1,28 | 1,23 | 1,20 |

✓ en moyenne pour les trois. **Couche par couche** (propre référence / meilleure autre) : batterie ✓ `one_drop` (1,00 / 1,43), ✓ `steppers` (1,29 / 1,32), **✗ `rockers` (1,28 / 1,26 : la
batterie du rockers générée est un peu plus proche du one drop, parce que le rockers de Dubroom met la caisse claire sur le 3)** ; basse ✓ `one_drop` (1,08 / 1,53), ✓ `rockers` (1,33 / 1,34), ✗ `steppers` (1,45 / 1,35) ;
comping ✗ `one_drop` (1,29 / 1,25) et `rockers` (1,51 / 1,28), ✓ `steppers` (1,22 / 1,28) : les références de comping des trois sous-styles se ressemblent (skank sur les contretemps, coups sur 2 et 4) et ce sont les
écarts du profil entier (vélocité étalée des sources séquencées, notes fantômes, tierce et septième ensemble, micro-timing du comping) qui dominent ; mise en place, tempo, swing ✗ pour les trois (la
référence de `steppers` est la plus proche de `one_drop` et de `rockers`, 0,69 et 0,67 ; `steppers` : 0,81 contre 0,80 pour `rockers`). **Pas poussé plus loin** : les différences de comping et de tempo entre sous-styles sont plus petites que les différences entre sources.

Distance de chaque sous-style à sa référence (grille du profil) : `one_drop` 1,13 (basse 1,08, comping 1,29, batterie 1,00, mise en place 1,15) ; `rockers` 1,22 (1,33, 1,51, 1,28, 0,75) ; `steppers` 1,19 (1,45, 1,22, 1,29, 0,81).
Les sous-styles n'ont pas de base (`main` ne connaît pas `--force-variant sous_style`) : ligne « sans imposition » de `main` : 1,434.

**Q1 : le comping n'a pas régressé** (attaques hors temps et anticipations, labo, grille du profil) :

| | hors temps | anticipations (dernière croche) | attaques par mesure |
|---|---:|---:|---:|
| références (Dubroom / G2G / Lakh) | 0,66 / 0,67 / 0,65 | 0,13 / 0,13 / 0,13 | 6,9 / 5,8 / 8,5 |
| `main` | 0,88 | 0,27 | 4,1 |
| **G4**, sans imposition | **0,67** | **0,14** | 7,6 |
| `one_drop`, `rockers`, `steppers` | 0,63 / 0,70 / 0,68 | 0,13 / 0,14 / 0,14 | 7,7 / 7,7 / 6,9 |

Tenu aussi par un test de contrat (`le_comping_ne_retombe_pas_dans_le_skank_pur_ni_les_anticipations` : hors temps 0,5 à 0,82, anticipations ≤ 0,25 par sous-style).

**Juge L4** (`make judge`, MAEST, 16 graines × 32 mesures, cible `gmd_reggae`) : P(cible) 2,3 % [IC90 de la base 1,6 ; 3,1] → **3,3 %** ; **non concluant** (le rang médian de la cible sur les références rendues
est 66/400 : le modèle ne reconnaît pas le reggae sous ce timbre). Le juge ne sépare pas les sous-styles. Rien à en conclure.

## 4. Décisions prises en l'absence du propriétaire

1. **Sous-style lu dans la grosse caisse** (aucune source ne l'étiquette) : la batterie de chaque référence est par construction la plus proche de son sous-style ; la basse, le comping et le tempo ne sont pas circulaires.
2. **Les sources ne sont jamais sommées** : chaque phrase de batterie (4 ou 2 mesures) tient les patterns d'une seule source ; la graine tire la source (poids total égal par source). Un pattern = motifs de mesure mesurés (part des mesures
   de la source qu'ils couvrent) plus un pattern probabiliste (le reste). Seuils par densité, vélocités de voix : service.
3. **`rockers` mêle deux jeux** (caisse claire sur le 3 chez Dubroom, sur 2 et 4 chez Groove2Groove et Lakh) : le profil joue les deux, par phrases.
4. **Le centile 90 du tempo est écarté** (séquence de Dubroom comptée à la blanche) ; plage 106–140 pour le profil.
5. **Poids des sous-styles** `one_drop` 3, `rockers` 3, `steppers` 2 : règle de métier (les effectifs de la banque dépendent de la règle de classement). `steppers` est celui de l'arc par défaut (étiquettes non préfixées) : c'est le jeu du GMD de 019.
6. **Comping `sparse` de `one_drop`** : une seule source (Dubroom, claviers) et aucun motif à ≤ 3 attaques vu dans 3 pièces : les motifs `sparse` sont empruntés à `rockers` et `steppers` (dit dans le commentaire de chaque motif).
7. **Pas d'orgue « bubble » couplé** : l'instrument d'accords est un groupe d'habillage (`comping`, indépendant du sous-style) et un champ de session ne se règle que par un groupe. Les croches continues du clavier de Dubroom sont dans les niveaux `medium` et `dense` (voix « clavier » dans le commentaire de chaque motif).
8. **Pas de ride, de crash ni de toms** dans les patterns (voix absentes du profil) : le ride de Groove2Groove (rockers : 2,9 coups par mesure) n'est pas joué.
9. **Sources NC** (Dubroom CC BY-NC-SA, Groove2Groove CC BY-NC) : seuls des agrégats entrent dans le profil ; mentions dans `[meta] corpus` et le README. **Statut à confirmer par le propriétaire** (comme `gmd_country`, `gmd_afrocuban`).
10. **Tests génériques** : `gmd_reggae` sort de `gmd_styles_profile_tests` (tempo 83–121, basse sur 0 et 7, arc à étiquettes `hat`) ; son contrat est `gmd_reggae_sous_styles_tests.rs`.

## 5. Lignes pour la table iReal (`019/t1-usage-training.md` § 2)

| Style iReal | Profil | Couv. | Plage (BPM) | Remarque |
|---|---|:-:|---|---|
| Reggae | `gmd_reggae` (`sous_style` = `one_drop` par défaut) | ✓ | 106–140 | 3 sous-styles (`sous_style`) : `one_drop` 124–140, `rockers` 110–135, `steppers` 106–130 ; un reggae lent (< 100) : hors plage, `SetBpm` |
| One Drop, Roots (libre) | `gmd_reggae` (`sous_style` = `one_drop`) | ~ | 124–140 | `roots` n'est pas séparé de `one_drop` |
| Rockers | `gmd_reggae` (`sous_style` = `rockers`) | ✓ | 110–135 | |
| Steppers | `gmd_reggae` (`sous_style` = `steppers`) | ✓ | 106–130 | grosse caisse à chaque noire |
| Dancehall, Ska, Rocksteady | `gmd_reggae` (repli) | ✗ | 106–140 | non séparés (dancehall), ni ska ni rocksteady dans les sources classées ; repli le moins faux : `steppers` |

À retirer de § 2 la ligne « Reggae | `gmd_reggae` | ✓ | 83–121 | GMD reggae : 2 fichiers » (remplacée par la première ci-dessus).

## 6. Écoute pour William (à ouvrir par William : aucun lien n'est ouvert par G4)

Imposer un sous-style dans le lien : `variant=sous_style:<nom>`. Dossier du profil : celui du worktree `feat-021-reggae`.

| Sous-style | Liens |
|---|---|
| `one_drop` | `harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-reggae/harmonium/profiles/gmd_reggae&seed=3&variant=sous_style:one_drop` · `seed=5` · `seed=11` |
| `rockers` | `…/profiles/gmd_reggae&seed=3&variant=sous_style:rockers` · `seed=5` · `seed=11` |
| `steppers` | `…/profiles/gmd_reggae&seed=3&variant=sous_style:steppers` · `seed=5` · `seed=11` |

À écouter en particulier : le **tempo** du one drop (124–140 : trop vif ? la grosse caisse sur le 3 seule à ce tempo), le **rockers** aux deux jeux de caisse claire (phrases de 4 mesures), la **basse qui joue
le temps 1** (la règle de 019 le laissait vide), le comping aux **coups sur 2 et 4** (Q1), les claviers (orgue du groupe `comping`) sur les croches continues, le mixage de 019 (non réglé par sous-style).

## 7. Limites

- Sous-style déduit de la grosse caisse ; `one_drop` : Dubroom (10 pièces d'un collectif) et 4 pièces Band-in-a-Box (2 styles) : « juste » au mieux ; Lakh : 2 pièces, « peu ».
- Les différences de comping, de basse et de tempo entre sous-styles sont faibles dans les sources : la séparation des sous-styles par les mesures du labo vient surtout de la batterie, qui est lue sur elle-même.
- Pas d'écoute, pas de `roots` ni de `dancehall`, pas d'orgue « bubble » couplé, pas de ride, pas de reggae ternaire, pas d'harmonie par sous-style.
- Le juge L4 est non concluant pour le reggae.

## 8. Reproduire

```sh
# labo (worktree wquintal/021-g4-reggae, venv 3.12 via uv, corpus/<source>/raw liens vers ~/orca/harmonium-cache/<source>)
make reggae-measures [REGGAE_REFRESH=1]
# moteur
python3 specs/021-sous-styles/g4/construire.py --refs <labo>/references/styles
make style-check PROFILE=gmd_reggae ALL_EXPOSED=1 ENGINE_DIR=<worktree> ENGINE_BIN=<harmonium-cli> PROFILES_DIR=<worktree>/profiles
```

## 9. Vérifications exécutées

- `cargo test --workspace -q --no-fail-fast` : 618 tests passés ; un échec, `profile_d2_main_note_reference`, dû à un test de régénération du golden tué en cours de route : relancé seul, il passe. `gmd_reggae_sous_styles_tests` (8), `gmd_styles_profile_tests` (9), `gmd_session_profile_tests` (4), `q0_straight_feel_tests` (1) verts sur le profil final.
- `cargo +nightly fmt --all --check` : propre ; clippy : avertissements existants, aucune erreur.
- CI GitHub de la PR #44 : `quality`, `Unit Tests`, `Security Scan`, `WebAssembly (déterminisme natif / wasm)` et le build du site passent.
- `make style-check PROFILE=gmd_reggae ALL_EXPOSED=1` : PASSE (section 3). Non exécutés ici : `harmonium_determinism/scripts/run.sh` en local (couvert par la CI), `--features odin`, `harmonium_bevy`, `cargo check harmonium_studio` (lancés en dernier, résultat non relevé).
