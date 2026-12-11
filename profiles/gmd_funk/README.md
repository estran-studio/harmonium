# Profil `gmd_funk` (phase 019, B4)

Accompagnement funk, doubles croches droites, sous une grille d'accords : basse, comping et batterie ne
dépendent que de l'accord publié (profil `loop`, pas de `[fixed_tonality]` (tonique tirée par `session.toml`), pas de piste `Melody`). Fait pour
training : l'utilisateur fournit sa grille, le profil joue dessous ; sans grille, une boucle de seize mesures
tirée à chaque chorus parmi dix-sept, étiquetées (vamps, ponts, grilles mobiles : « Grilles par chorus (021/G1) »).

Le nom est celui de la source qui définit le style (principe VII) : le style `funk` du Groove MIDI
Dataset. Il ne dit rien d'un « funk » général : un kit électronique, quatre batteurs, une basse
calibrée sur vingt solos de fusion/funk.

## Provenance et droits

| Couche | Source | Licence | Mention (aussi dans `[meta] corpus`) |
|---|---|---|---|
| Batterie : groupes de mesures, patterns, phrases, relances, micro-timing, tempos | Groove MIDI Dataset v1.0.0, style `funk` : 36 fichiers `beat` (4 batteurs, 1 904 mesures, « assez »), 41 fichiers `fill` (2 batteurs, 52 mesures, « juste »). SHA256 de l'archive vérifié avant toute lecture : `651cbc52…1dcc1e` | CC BY 4.0 | Gillick, Roberts, Engel, Eck, Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019 ; Google LLC |
| Basse : registre, parts d'approche, rythme harmonique, tempos, longueurs de chorus | Weimar Jazz Database v2.1, `rhythmfeel = FUNK` : 20 solos, 16 avec mesures valides, 928 mesures, 31,3 min, « juste » | ODbL 1.0 (contenus DbCL 1.0) | « Contains information from the Weimar Jazz Database (Jazzomat Research Project, HfM Weimar), which is made available here under the Open Database License (ODbL) … » (ODbL §4.3) |
| Basse (riffs), comping, grilles par défaut, arc, mixage | Règles de métier écrites pour ce profil | — | Aucun corpus ouvert ne mesure les croches d'une basse funk (WJazzD : une hauteur par temps) ni le comping |

Aucune note de solo, aucune ligne de basse, aucune mesure d'un enregistrement n'est copiée : seuls des
agrégats (probabilités par pas, comptes, parts, centiles) servent. Les fichiers MIDI du GMD ne sont pas
dans le dépôt. Mesures du labo : `harmonium_lab/references/gmd-funk/`, `references/wjazzd-funk/`,
`references/l2-ingestion.md` ; la batterie est régénérée par
`specs/019-bibliotheque-accompagnements/b47_batterie.py gmd_funk` (labo en lecture seule).

## Mesure → valeur

| Paramètre | Valeur | Mesure source |
|---|---|---|
| `meter.steps_per_bar`, `default_swing_ratio` | 16 pas, 0,5 | GMD funk : 34 fichiers sur 36 « straight » (grille 16 pas, doubles croches), rapport de swing médian 0,500 (p10 0,480, p90 0,500) |
| `default_bpm` | 96 | GMD funk `beat` 4/4 droit : médiane 96 (moyenne 97,6) |
| `min_bpm` | 80 | GMD p10 80 ; WJazzD FUNK minimum 84 |
| `max_bpm` | 130 | GMD p90 112 ; WJazzD FUNK médiane 117,8, p75 144,9 ; 130 : au-dessus des deux médianes, sous le p75 de WJazzD (choix, pas une mesure) |
| Longueur du chorus | 16 mesures | WJazzD FUNK : 24 chorus complets, 16 mesures (7), 12 (5), autres (12) |
| Grilles par défaut | 17 boucles de 16 mesures étiquetées `vamp_un`, `vamp`, `pont`, `mobile`, tirées à chaque chorus sous le groupe `grille` ; un accord par mesure ou par deux mesures, un changement au temps 3 dans une boucle | WJazzD FUNK : 82 % de mesures à un accord (IC 61–97 %), changement sur le temps 1 dans 74 % des cas et sur le temps 3 dans 25 %, accord de 2 temps (49 %) ou 4 temps (46 %) ; 1,0 changement d'accord par mesure (médiane), 68 % de fenêtres de huit mesures en vamp ; LMD 37 %, RWC 49 %, PDMX 21 % (accords inférés) |
| `bass.low`, `high`, `walk_low`, `walk_high` | 30, 41, 28, 53 | WJazzD FUNK : hauteur de basse p1 31, p99 51, étendue 28 à 53 ; la fondamentale se place dans 30..41, l'octave monte à 53 |
| `bass.passing` | `none_weight` 68, chromatique 22, degré de gamme 10 | WJazzD FUNK : approche du temps 4 avant un changement à la barre : aucune 68 % [62–73], chromatique 22 % [17–28], diatonique 10 % [6–16] (494 événements, 12 solos) |
| Batterie : groupes de mesures | 12 groupes (k-moyennes) dont 8 retenus : 20 mesures, 3 fichiers, 2 batteurs au moins, aucun fichier au-delà de 60 % ; un timekeeper d'au moins 4 coups et une caisse claire au temps 2 ou 4 | GMD funk `beat` (voir « Batterie ») |
| Batterie : seuils par densité | densité 0 : timekeeper ≥ 0,5, grosse caisse et caisse claire ≥ 0,75 ; densité 1 : tout ≥ 0,5 ; densité 2 : grosse caisse, caisse claire, cross-stick ≥ 0,3, le reste ≥ 0,5 | probabilités par pas du groupe |
| Batterie : phrases | 21 suites de 2 et 4 mesures (≥ 3 occurrences sur ≥ 2 batteurs), poids = occurrences, 3 densités, `part_end` pour les suites dont la dernière mesure change de groupe | GMD funk `beat`, fenêtres alignées sur la première mesure |
| Batterie : relances | 4 groupes de fichiers `fill` (1 mesure du pas 0 : 21 et 5 fichiers ; 2 mesures du pas 14 : 6 ; 2 mesures du pas 0 : 4), densités 1 et 2 | GMD funk `fill` : départ au temps 1 dans 27 fichiers sur 40, au temps 4 dans 7 ; 1 mesure dans 28 fichiers, 2 dans 11 |
| `fills_none_weight` | 29 (44 % de fins de phrase sans relance) | valeur de service : le GMD isole les relances, la part de fins de phrase sans relance n'y est pas mesurable |
| `performance.tracks.Percussion*.voices` | une entrée par note GM jouée, `on_beat` et `off_beat` en fraction de pas, sans `jitter` | GMD, médianes en ms de l'écart à la grille par rôle (groupe 4/4 droit, pondérées par l'effectif), converties au tempo par défaut ; table dans « Habillage par graine » |
| Niveau de chaque voix de batterie | gain par rôle, voir le script | LUFS en solo mesuré sur le kit 128/0 de GeneralUser GS à vélocité 50 et 100, droite en log2 de la vélocité, niveau visé par rôle |
| `mix.tracks` | accords −17 dB, basse −18,5 dB, percussion −19 dB, maître +25 dB | LUFS intégrés en solo, graine 1, 40 mesures : accords −25,6, basse −25,0, batterie haute −25,7, grosse caisse −31,6, mix −21,2 |

Valeurs de métier, aucune mesure (listées dans les commentaires du `profile.toml`) : les riffs de basse
(croches et doubles croches syncopées, fondamentale-octave, quinte et septième mineure, sans tierce
parce que le riff ignore la qualité de l'accord), les rythmes de comping (banque d'une mesure : tenues,
croches décalées, doubles croches avec notes fantômes à probabilité réduite) et leurs phrases, l'arc
sur cinq chorus, le gratté de la guitare, le mixage.

## Ce que le profil joue

- **Grille** : dix-sept boucles de seize mesures en mi dorien (mi dorien par défaut ; la session tire la tonique, voir « Habillage par
  graine »), relatives à la tonique, tirées à chaque chorus sous le groupe `grille` (`vamp`, `pont`, `mobile`) : vamps à un accord
  (`I9`, `Im7`), vamps à deux accords alternés à la mesure ou aux deux mesures (`Im7`/`bIIImaj7`, `I9`/`IV9`, `Im7`/`IV7`, `Im7`/`bVII7`,
  `I`/`bVII` en triades), ponts (vamp de huit mesures puis `IVm7`, `bVImaj7`, `V7` ; `I9` 8 puis `IV9` 4), grilles mobiles à un accord par mesure
  (`I9 IV9 I9 V7`, `Im7 bVImaj7 bVII7 Im7`, triades `I IV I V`). Détail et poids : « Grilles par chorus (021/G1) ». Training la remplace par la sienne.
- **Basse** (basse aux doigts, GeneralUser GS 33) : huit riffs de une ou deux mesures, `reference =
  "chord_root"` : ils suivent l'accord publié et arrivent sur sa basse à chaque changement. Le plan de
  motifs est fixé par air ; une approche chromatique ou diatonique (parts mesurées) précède une note de
  riff différente.
- **Comping** (guitare claire 27, notes guides : tierce, septième, tension de la qualité ; gratté de
  quelques millisecondes) : douze rythmes d'une mesure en trois étiquettes (`sparse` : tenues ; `medium` :
  croches décalées ; `dense` : doubles croches à notes fantômes) et dix-sept phrases de 2 et 4 mesures
  (suites de ces rythmes, une mise en place `part_end` par étiquette).
- **Batterie** (kit standard 128/0) : 24 patterns (8 groupes de mesures × 3 densités), 102 phrases
  (21 suites × 3 densités, plus 13 suites aussi en `part_end`), 8 relances (4 × 2 densités).
- **Arc** (cinq chorus par air, nombre connu) : exposition (comping `sparse` ou `medium`, batterie claire,
  doux), deux chorus de corps (`medium` ou `dense`, un break de guitare à mi-chorus ou un break guitare +
  basse avant le chorus suivant), sommet (`dense`, plus fort, stop-time une fois sur deux), retombée
  (`sparse`, stop-time sur le un des deux dernières mesures). Au-delà de cinq chorus : sommet puis corps
  et sommet en boucle.

## Habillage par graine (`session.toml`, A2 ; R2-styles)

Une graine tire **un habillage** : un tirage indépendant par groupe, tous les groupes se combinent (9 groupes,
32 variantes, **73728 habillages possibles**). Le tirage est stable par graine, rejoué après un seek, et **l'hôte gagne** : `SetBpm` impose le tempo, `SetSwing`
le swing, `[fixed_tonality]` du profil de l'hôte (la grille de training, transposée par lui) la tonalité (la variante est
alors ignorée) ; programmes, voicings, registre, énergie et arc n'ont pas de commande (un hôte qui n'en veut pas installe
un profil sans `[session]`). Ce profil n'a donc **plus de `[fixed_tonality]`** : la tonalité par défaut (mi dorien) n'est
que la plus pondérée.

| Groupe | Variantes (poids) | Ce que règle le groupe | D'où vient la valeur |
|---|---|---|---|
| `tempo` | lent (2), medium (3), vif (2), rapide (1) | tempo (plage de BPM, un entier tiré) | GMD : centiles des BPM des fichiers `beat` |
| `tonalite` | mi_dorian (3), la_dorian (2), re_dorian (2), sol_dorian (1) | tonique et mode du premier air (grille relative transposée) | métier : tonalités courantes du style |
| `comping` | guitare_claire (3), guitare_sourdine (2), clavinet (2), piano_electrique (1) | programme des accords | métier |
| `basse` | doigts (3), slap (2), synthetique (1), mediator (1) | programme de la basse | métier |
| `kit` | standard (3), room (2), power (1), electronique (1) | kit de la banque 128 | métier ; le GMD est joué sur un kit électronique Roland TD-11 |
| `voicing` | notes_guides (3), shell (2), drop_2 (1) | famille de voicings du comping | métier |
| `registre` | normal (4), haut (1) | octave du comping | métier |
| `energie` | doux (1), normal (2), fort (1) | multiplicateurs d'intensité et de densité de base | service |
| `arc` | defaut (3), orchestre (2), direct (1), montee (1) | arc : `[arc]` du profil ou arc nommé de `session.toml` | service (aucun corpus ne donne l'arc d'un morceau) |

Les arcs nommés (`orchestre` : le comping et le kit changent de chorus en chorus et reviennent aux programmes de la session ;
`direct` : pas d'exposition ; `montee` : un cran par chorus) sont écrits dans `session.toml`, mêmes valeurs de service que
`arc.toml`. Tous les instruments sont des programmes General MIDI de GeneralUser GS (banque 0) et des kits de la banque 128
(0, 8, 16, 24, 25), vérifiés dans la banque ; aucune zone Odin (D1).

**Micro-timing par voix** (`performance.tracks.Percussion*.voices`, A6) : médianes de l'écart à la grille mesurées dans le
GMD (groupe 4/4 droit de `funk`, pondérées par l'effectif), en **fraction de pas au tempo par
défaut (96 BPM)** : un pas = 15 000 / BPM ms ; les décalages mesurés en ms ne suivent donc pas exactement le tempo tiré
(à 130 BPM le même retard en ms vaut 24 % de pas de plus). `jitter` : amplitude d'un tirage uniforme dont l'écart-type est celui
mesuré, plafonnée à 0,1 pas (borne du schéma ; l'écart-type mesuré est de 0,11 à 0,20 pas). Aucun `jitter` : la basse à notes de passage partage son tirage avec la percussion (contrat `passing_keeps_neighbour_tracks…`).

| Voix | Note GM | Sur le temps (pas) | Hors temps (pas) | Jitter (pas) |
|---|---:|---:|---:|---:|
| kick | 36 | -0.069 | -0.040 | — |
| sidestick | 37 | -0.122 | -0.089 | — |
| snare | 38 | -0.064 | -0.017 | — |
| hat_closed | 42 | -0.030 | -0.043 | — |
| tom_low | 43 | -0.131 | -0.111 | — |
| hat_pedal | 44 | -0.146 | -0.133 | — |
| hat_open | 46 | -0.030 | -0.080 | — |
| tom_mid | 47 | -0.107 | -0.104 | — |
| crash | 49 | -0.061 | -0.028 | — |
| tom_high | 50 | -0.109 | -0.101 | — |
| ride | 51 | -0.042 | -0.059 | — |
| ride_bell | 53 | -0.144 | -0.104 | — |

**Coups probabilistes** (`probability`, A6) : 84 coups de `percussion.toml` jouent avec la probabilité par pas mesurée dans le
groupe (grosse caisse, caisse claire, cross-stick entre 0,08 et le seuil de la densité ; notes fantômes à la densité 2),
au lieu d'un coup certain dès 0,25 (0,3 pour funk et New Orleans) ou absent : le tirage est sans état (graine, mesure, pas, note) donc stable par graine.

**Voicings** : `chords.color` (tension 9, 11 ou 13 que la qualité permet, jamais en conflit avec la grille, D4) et
`chords.register_drift` (dérive bornée du centre) sont déclarés ; ils n'agissent que sur les familles de voicings qui les
lisent (pas `close_triad`).

## Contrat et preuves

`harmonium_core/tests/gmd_funk_neworleans_profile_tests.rs` (flux de `MeasureSnapshot`, graines 1, 2, 3, 17
et 1 à 16) : grille par défaut = une des treize formes écrites (≥ 3 tirées sur 16 graines ; chaque chorus en joue une) ; basse sur la
basse publiée à chaque changement, dans la fenêtre du profil ; basse limitée à fondamentale, quinte,
septième, octave et approches ; comping dans l'accord publié, sans sa fondamentale, dans la tessiture ;
batterie dans le kit, grosse caisse et backbeat ; feel droit en 16 pas, tempo dans 80..130 ; arc :
exposition et retombée plus légères que le sommet, stop-time de la retombée ; mêmes graine, même sortie, et
≥ 14 comping, ≥ 14 batteries, ≥ 12 basses distincts sur 16 graines. Variété et distance au corpus :
`specs/019-bibliotheque-accompagnements/b47-funk-neworleans.md`.

## Limites

- **Batterie : des composites, pas des mesures.** Chaque pattern est un agrégat de probabilités par pas d'un
  groupe de mesures (k-moyennes) : rigide (les notes fantômes de la caisse claire et les grosses caisses rares sont des coups probabilistes, `probability` = fréquence mesurée, A6 : 84 coups ; le reste est un seuil à 0,5). Quatre batteurs, un kit
  électronique : un idiome de batteur, pas du funk en général. Les patterns ne sont pas validés à l'écoute
  (D5) mais mesurés (preuve chiffrée).
- **Phrases du GMD** : fenêtres de 2 et 4 mesures alignées sur la première mesure de fichiers de 30 à 90
  mesures, sur les groupes de mesures du profil ; pas de phrases de 8 mesures (aucune suite de 8 groupes
  vue 3 fois). Le comping n'a aucune source : ses phrases sont écrites.
- **Relances** : 4 groupes seulement, 2 batteurs ; une relance de deux mesures dure toute la fin de phrase
  (pas de charleston) ; `fills_none_weight` est un réglage.
- **Basse** : WJazzD ne dit rien des croches, des notes fantômes ni des silences (L2 § 6 point 8) : les riffs
  sont écrits. La part d'arrivée sur la basse de l'accord au changement (45 % [34–63]) n'est pas
  reproduite : un riff arrive toujours sur la basse publiée. L'approche mesurée (aucune 68 %, chromatique
  22 %, diatonique 10 %) vaut pour le temps 4 avant un changement à la barre ; le moteur l'applique à tout
  changement de hauteur du riff (`next_target_differs`), donc plus souvent qu'à la mesure. Pas de passage
  sur un coup du riff : la part jouée est inférieure à la part mesurée quand le riff attaque le pas 12.
  Le plan de motifs de basse est fixé par air : la basse ne change pas d'un chorus à l'autre
  (A4 de la vague 3 l'étendra). 16 solos et 12 pour les parts « au changement » : intervalles de confiance
  larges, 8 solos sur 20 sur un vamp (55 % des mesures).
- **Micro-timing** : médianes par voix (A6, R2) ; la dispersion mesurée (0,11 à 0,20 pas) n'est pas reproduite : un `jitter` de batterie partage son tirage avec la basse à notes de passage et la déplacerait (contrat `passing_keeps_neighbour_tracks_and_strong_bass_unchanged`). Le décalage est mesuré en ms et converti au tempo par défaut : il dérive de la mesure aux autres tempos tirés.
- **Swing** : droit, 0,5, tous tempos (GMD funk) ; la courbe de swing selon le tempo (A6) ne concerne pas ce
  feel. Rien de ternaire : `funk/purdieshuffle` (B6) n'est pas lu.
- **Tempo** : WJazzD FUNK n'a rien au-dessus de 160 BPM ; le GMD funk n'a qu'un fichier rapide (125). Le
  tempo ne change pas d'un chorus à l'autre.
- **Habillage par graine** (R2) : groupes indépendants, aucun lien entre kit, tempo et instruments (un kit « power » peut tomber avec le tempo le plus lent) ; tonalités, instruments, kits, voicings, registre, énergie et arcs sont de métier, jugés par des preuves chiffrées seulement (D5). Les options de marche d'A4 (notes fantômes, croches, notes répétées, arrivée) sont exclusives de `motifs` et de `passing` : la basse garde ses riffs.
- **Mixage** : réglé au LUFS en solo (graine 1), aucune écoute ; la grosse caisse et le charleston partagent
  le canal 9 du kit GM, le niveau de `PercussionHigh` gagne, la grosse caisse se règle par sa voix.

## Grille par chorus (A7, `harmony.tour_variants = 4`)

La grille tirée une fois par air et tenue à chaque chorus (0 % de mesures d'accord changées d'un chorus au suivant) est
remplacée par un tirage par chorus : le chorus `n` joue le tirage `n mod 4` (le premier est celui de l'air). Mesuré par
`harmonium-lab seed-variety --chorus 4` (16 graines × 4 chorus ; avant → après) : accords changés d'un chorus au suivant
0 % → 70 %, paires de chorus identiques 100 % → 22 %, suites d'accords distinctes sur 16 graines 5 / 16 → 16 / 16 ;
basse changée (elle suit la fondamentale des accords) 9 % → 43 %. Poids et progressions de métier, aucun corpus de grilles.

## Grilles par chorus (021/G1, `TUNING_VERSION` 42)

Compte rendu : `specs/021-sous-styles/g1-harmonie-funk-blues.md` ; écrit par `specs/021-sous-styles/g1/construire.py` ; mesures : `harmonium_lab
references/styles/harmonie/README.md` § 6. Le groupe de session `grille` (exposé à l'hôte, `exposed = ["grille"]`) règle les étiquettes d'harmonie ;
**chaque chorus tire sa boucle** parmi celles de ces étiquettes (le tirage par chorus de A7, `tour_variants`, ne joue plus : les parties étiquetées
ont leur propre flux). La grille de l'utilisateur (training) reste prioritaire.

| Variante (poids) | étiquettes (poids) | ce que la variante joue |
|---|---|---|
| `vamp` (3) | `vamp` 5, `vamp_un` 1, `pont` 1 | vamps à un ou deux accords, ponts ; 95 % des fenêtres de huit mesures en vamp |
| `pont` (3) | `pont` 4, `vamp` 1 | vamp puis pont (`IV`, `bVI`, `V7`) ; 68 % |
| `mobile` (4) | `mobile` 4, `pont` 1 | un accord par mesure, trois ou quatre accords sur huit mesures ; 5 % |

| Boucle (étiquette, poids) | seize mesures |
|---|---|
| `vamp_un` 1 | `I9` ; `Im7` |
| `vamp` 3 | `Im7`/`bIIImaj7` à la mesure ; `I9`/`IV9` à la mesure |
| `vamp` 2 | `Im7` 2 / `IV7` 2 ; `Im7`/`bVII7` à la mesure |
| `vamp` 1 | `Im7` 2 / `IVm7` 2 ; `I`/`bVII` (triades) à la mesure |
| `pont` 3 | `Im7`/`bVII7` à la mesure × 4, `IVm7` 2, `Im7` 2, `bVImaj7`, `bVII7`, `V7` 2 ; `Im7` 4, `IV7` 4, `Im7` 4, `IVm7` 2, `V7` 2 |
| `pont` 2 | `I9` 8, `IV9` 4, `I9` 3, `V7` |
| `mobile` 3 | `Im7 IVm7 Im7 bVII7` ; `I9 IV9 I9 V7` (à la mesure, × 4) |
| `mobile` 2 | `Im7 bVImaj7 bVII7 Im7` ; triades `I IV I V` ; triades `Im bVII bVI bVII` ; huit mesures `Im7` 2, `IVm7` 2, `Im7` 2, `bVII7`, `V7` à la blanche, `bVII7`, deux fois |

**D'où viennent les valeurs.** Mesuré (labo, sources séparées) : le vamp est une forme du funk, pas un défaut : fenêtres de huit mesures en vamp
0,37 (LMD, accords inférés), 0,49 (RWC), 0,21 (PDMX), 0,68 (WJazzD FUNK, accords annotés) ; WJazzD FUNK a aussi 1,0 changement d'accord par mesure (un vamp
à deux accords alterne à la mesure : suites `Im-bIII`, `I7-IV7`, `Im-IVm`, `I-bVII`) ; Chordonomicon (événements, accords répétés fusionnés) ne le voit
pas (0,10). Suites les plus fréquentes : `I-IV`, `IV-I`, `I-V`, `Im-bIII`, `Im-IVm`, `I-IV-I`, `I-IV-I-V` ; 47 % d'accords majeurs sans septième dans
Chordonomicon FUNK, d'où les trois boucles en triades. **Écrit par règle de métier** (aucune source ne le donne) : les poids des boucles et des variantes,
le pont sur le `IV` ou le `bVI`, la part des vamps à un accord (1 sur 18 : LMD n'a aucune pièce entièrement en vamp).

**Mesure du moteur** (`harmony_report engine`, 16 graines × 48 mesures, grille du profil ; référence de la banque = médiane de LMD, PDMX, RWC) :

| mesure | avant (41) | après (42) | référence | WJazzD FUNK |
|---|---:|---:|---:|---:|
| changements d'accord par mesure | 0,31 | 0,83 | 1,51 | 1,00 |
| accords distincts sur 16 mesures | 2,5 | 3 | 4,11 | 2,67 |
| fenêtres de huit mesures en vamp | 0,74 | 0,50 | 0,37 | 0,68 |
| part de temps en septièmes | 1,00 | 0,90 | 0,55 | 0,55 |
| part d'accords de dominante | 0,66 | 0,51 | 0,18 | 0,34 |
| dominantes secondaires | 0,16 | 0,06 | 0,02 | 0,04 |
| répétition de l'accord à 8 mesures | 0,70 | 0,56 | 0,44 | 0,70 |
| écart d'harmonie moyen du labo | 2,32 | 1,32 | — | — |

Les septièmes et les dominantes restent plus hautes que les sources : les MIDI d'amateurs inférés lisent les accords de neuvième et de septième en triades
(biais mesuré : labo, README harmonie § 4) et WJazzD FUNK est du jazz-funk à accords suspendus ; `I9` comme tonique est un accord de dominante par construction.
`make style-check PROFILE=gmd_funk` PASSE (harmonie 2,231 → 1,588, aucune autre couche ne bouge de plus de 0,01).

<!-- q0:début -->
## Corrections Q0 (phase 020, `TUNING_VERSION` 34)

Compte rendu, mesures avant / après et limites : `specs/020-qualite-des-styles/q0-corrections-rapides.md`. Scripts : `specs/020-qualite-des-styles/q0/` (`appliquer.py` : accents et mise en place, `batterie.py` : groove de batterie).

- **Accents du comping** (règle de métier : le « un » (temps 1) très appuyé, 3e double croche accentuée (syncope), scratchs fantômes aux 1res doubles croches). Chaque coup garde la vélocité de 019 et reçoit un écart selon sa place, forme `funk_comp`, amplitude 20, décalage de niveau -3 (le niveau moyen est conservé : la calibration du mixage reste valable) ; appuyés : temps 1 (+1), temps 3 (+0,3), 3e double croche (+0,3), attaque anticipée (+0,7) ; légers : 1re double croche (-0,8) ; coups probabilistes : -0,9 de plus. Plage de vélocité des accords et de la basse : 32 à 118 (`velocity_min`, `velocity_max` d'A6).
- **Accents de la basse** : règle de métier déjà portée par les motifs de 019 (écart-type ≥ 9,8) : inchangée.
- **Groove de batterie** : phrases et patterns de 019 inchangés ; probabilité des coups secondaires 0,95, 0 note(s) fantôme(s) à 0,45, exposant des probabilités 1, phrases tenues ×1, part de fins de phrase sans relance ×2.
- **Mise en place** : basse sur les décalages de la grosse caisse (A6, par pas), accords sur la moyenne caisse claire / timekeeper ; `jitter` basse 0,02 et accords 0,02 pas (celui de la batterie est déjà mesuré) ; égrenage ancré sur la première corde quand le profil en a un (`anchor = 0`).

<!-- q0:fin -->

## Corrections Q1 (phase 021, `TUNING_VERSION` 37)

Compte rendu, sources et mesures avant / après : `specs/021-sous-styles/q1-corrections.md`. Données seulement.

- **Vélocité des toms et de la charleston ouverte** : voix `tom_high` 48 → 108, `tom_low` 60 → 120, `open` 54 → 118 de `percussion.toml` (les toms ne jouent que dans les relances, aux deltas de -32 à 0 ; la charleston ouverte aux deltas de -19 à -1). Mesuré par le labo : toms 37 → 94, charleston ouverte 34 → 91 ; cibles : toms GMD 105 / LMD 90, charleston ouverte GMD 98 / LMD 92 / RWC 99. Écart à la banque : toms 4,0 → 0,73, charleston ouverte 4,0 → 0,44 ; distance de la batterie 1,56 → 1,34.

<!-- q1:fin -->

## Corrections Q2 (phase 021, `TUNING_VERSION` 37)

Compte rendu, sources et tableaux avant / après (banque agrandie) : `specs/021-sous-styles/q1-corrections.md`, section Q2. Données seulement.

- **Voicings du comping** : groupe `voicing` : triades serrées 4, structure supérieure 3, drop 2 1 (avant : notes guides 3, coquille 2, drop 2 1). Tierce + septième 0,80 → 0,48 (cible 0,34), fondamentale 0,17 → 0,52 (0,59), tension 0,32 → 0,17 (0,30). Distance du comping 1,46 → 1,26.

<!-- q2:fin -->
