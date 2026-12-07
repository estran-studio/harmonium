# Q1 — corrections nettes des profils d'après la distance du labo (phase 021)

**Statut** : livrée le 2026-12-06 sur la branche `feat/021-q1-corrections` (worktree moteur ; non fusionnée). **`TUNING_VERSION` 37** : le 36 est réservé au pilote P1 (`gmd_afrocuban`, sous-styles) ; la fusion de P1 et de Q1 ne se contredit pas (Q1 ne touche ni `gmd_afrocuban` ni le code du moteur, sauf la constante et son commentaire). Données seulement : `profiles/<id>/{profile,percussion}.toml` et les README de profil.

Rien n'a été écouté : l'agent n'ouvre jamais le studio. William écoute avant de déclarer un style fini (décision de 020) ; liens d'écoute en bas.

## Méthode

- **Mesure** : labo `harmonium_lab`, tâche `make styles-distance` (L3), worktree `~/orca/workspaces/harmonium_lab/q1-mesure` (branche `wquintal/021-q1-mesure`, d'après `main` `c883f8f`), 16 graines × 48 mesures par profil, grille par défaut du profil puis grille utilisateur de training, hors ligne, sans audio. Banque de références : celle de `main` du labo (`references/styles`, S1-020-1). L'« avant » est rejoué ici avec le moteur `18764f4` (identique à celui de L3 : mêmes JSON au chiffre près) ; l'« après » avec le binaire `release` de la branche (`TUNING_VERSION` 37). Commande :
  `make styles-distance ENGINE_DIR=<worktree moteur> ENGINE_BIN=<worktree moteur>/target/release/harmonium-cli STYLES_DIST_OUT=target/q1-distance STYLES_DIST_ONLY="swing ballad jazz_waltz bossa samba baiao funk soul reggae rock pop blues_shuffle"`.
- **Cible** d'une correction : la valeur de la source directe la plus proche ; quand plusieurs sources existent, leur **médiane** (la distance du labo est une moyenne sur les sources : la médiane la minimise) ; quand l'unique source est LMD (séquencé, ses vélocités sont celles d'un fichier) ou que la correction ferait disparaître un son (grosse caisse du baião), **la moitié de l'écart**. Les moitiés sont dites dans le tableau.
- **Critère** : chaque changement réduit l'écart (ou la distance) de la métrique visée et aucune couche d'aucun profil, sous aucune des deux grilles, ne s'éloigne de plus de 0,05. Pire cas mesuré : **+0,002** (`gmd_reggae`, basse, grille utilisateur). Aucun retour en arrière n'a été nécessaire sur un changement gardé ; deux essais ont été abandonnés (voir « Essais écartés »).
- **Profils non visés identiques à `18764f4`** : MIDI et vérité terrain (`harmonium-cli --export --bars 48 --profile <dossier> --seed <n> --record-midi … --record-truth …`, comparés par `cmp`) de 3 graines × 48 mesures, rendus avec le même binaire sur les profils de `18764f4` (`git archive`) et de la branche : **23 profils sur 32 octet pour octet identiques** (dont `gmd_afrocuban`, `gmd_latin_brazilian_samba`, `gmd_pop`, `gmd_blues_shuffle` et 19 autres), les 9 profils visés différents.

## Distance avant → après, par style et par couche

Moyenne des couches, grille par défaut ; « 1,0 » = l'écart typique entre deux styles de la banque. **Gras** = changé (le tableau ne montre pas les variations inférieures à 0,005).

| style | profil | basse | comping | batterie | mise en place | moyenne |
|---|---|---|---|---|---|---|
| `swing` | `wjazzd_swing` | 0,88 | 1,74 | 1,51 → **1,32** | 1,18 | 1,32 → **1,28** |
| `ballad` | `wjazzd_ballad` | 1,18 | 1,72 | 2,40 → **2,27** | 1,19 | 1,62 → **1,59** |
| `jazz_waltz` | `gmd_jazz_waltz` | 0,72 | 1,57 | 2,38 → **2,29** | 0,78 | 1,36 → **1,34** |
| `bossa` | `gmd_latin_brazilian_bossa` | 1,08 → **0,98** | 1,20 | 1,83 | 1,24 | 1,34 → **1,31** |
| `samba` | `gmd_latin_brazilian_samba` | 1,50 | 2,13 | 1,16 | 1,55 | 1,59 |
| `baiao` | `gmd_latin_brazilian_baiao` | — | — | 1,36 → **1,19** | 0,48 | 0,92 → **0,83** |
| `funk` | `gmd_funk` | 1,62 | 1,39 | 1,56 → **1,33** | 0,83 | 1,35 → **1,30** |
| `soul` | `gmd_soul` | 1,56 | 1,53 → **1,37** | 1,28 | 0,50 | 1,22 → **1,18** |
| `reggae` | `gmd_reggae` | 1,47 | 1,60 → **1,56** | 1,55 → **1,43** | 0,89 | 1,38 → **1,34** |
| `rock` | `gmd_rock` | 1,20 | 1,05 | 1,42 → **1,39** | 0,83 | 1,13 → **1,12** |
| `pop` | `gmd_pop` | 1,30 | 1,34 | 1,39 | 0,69 | 1,18 |
| `blues_shuffle` | `gmd_blues_shuffle` | 1,15 | 1,11 | 1,48 | 0,91 | 1,16 |

Grille utilisateur de training (moyenne) : swing 1,25 → 1,21 ; ballad 1,63 → 1,61 ; valse 1,37 → 1,34 ; bossa 1,30 → 1,26 ; baião 0,89 → 0,81 ; funk 1,34 → 1,29 ; soul 1,21 → 1,18 ; reggae 1,41 → 1,37 ; rock 1,18 → 1,17 ; samba, pop, blues inchangés.

## Étape 1 — vélocités de batterie par voix (constat 3)

Champ : `profiles/<id>/percussion.toml`. Valeur du labo = vélocité moyenne par rôle du GMD (MIDI rendu, 16 graines). Une voix s'additionne au `delta_velocity` du coup (`vélocité = voix + delta + humanisation`, `percussion_velocity` vaut 1,0 au niveau d'émotion neutre) : changer la voix décale toute la moyenne d'autant.

| profil | champ | avant → après | mesuré (labo) avant → après | cible (sources) | écart à la banque avant → après |
|---|---|---|---|---|---|
| `wjazzd_swing` | voix `tom` | 40 → 84 | 36 → 78 | 80 (médiane : GMD 87, LMD 78, RWC 80) | 4,0 → 0,33 |
| `wjazzd_ballad` | voix `tom` | 41 → 70 | 44 → 73 | 102 (LMD seul) : **moitié** | 4,0 → 2,8 |
| `wjazzd_ballad` | voix `pedal` | 58 → 74 | 53 → 68 | 86 (LMD seul) : **moitié** | 2,9 → 1,6 |
| `gmd_jazz_waltz` | voix `pedal` | 58 → 83 | 54 → 78 | 105 (LMD seul) : **moitié** | 4,0 → 2,5 |
| `gmd_funk` | voix `tom_high` / `tom_low` | 48 / 60 → 108 / 120 | 37 → 94 | 97 (médiane : GMD 105, LMD 90) | 4,0 → 0,73 |
| `gmd_funk` | voix `open` | 54 → 118 | 34 → 91 | 98 (médiane : GMD 98, LMD 92, RWC 99) | 4,0 → 0,44 |
| `gmd_latin_brazilian_baiao` | voix `tom_high` / `tom_low` | 48 / 60 → 79 / 91 | 55 → 86 | 86 (GMD seul) | 3,0 → 0,02 |
| `gmd_latin_brazilian_baiao` | voix `kick` | 86 → 61 | 87 → 62 | 37 (GMD seul) : **moitié** (zabumba à garder audible) | 2,3 → 1,2 |
| `gmd_reggae` | `delta_velocity` des coups `pedal` (pas 0 ; 4 patterns) | 63 / 65 → 20 | 121 → 80 | 82 (médiane : Dubroom 108, LMD 79, RWC 84, GMD 45) | 3,1 → 1,5 |
| `gmd_reggae` | `delta_velocity` des coups `open` (pas 14 ; 4 patterns) | 51 → 3 | 122 → 77 | 79 (médiane : GMD 64, Dubroom 67, LMD 91, RWC 113) | 2,9 → 1,7 |

Distance de la couche batterie : swing 1,51 → 1,32 ; ballade 2,40 → 2,27 ; valse 2,38 → 2,29 ; funk 1,56 → 1,33 ; baião 1,36 → 1,19 ; reggae 1,55 → 1,43 (avec le comping, voir étape 3 : 1,55 → 1,43 vient de cette étape seule).

Choix et réserves :

- **Reggae** : la voix n'est pas la bonne prise : les quatre coups `pedal` (pas 0) et `open` (pas 14) de 019 portaient des deltas de +63/+65 et +51 sur des voix à 62 et 76, soit 125 à 127 (saturés) ; la médiane du GMD pour le rôle est 45 et 64. On corrige les deltas (les voix gardent leur niveau). La médiane des sources, pas le GMD seul (45, très en dessous des trois autres), est la cible de la pédale : `reggae` a quatre sources directes.
- **Baião, grosse caisse** : cible GMD 37 (seule source) ; 019 avait monté la zabumba pour l'audibilité et, à la vélocité 32, le modulateur par défaut du SoundFont 2.01 retire 24 dB (Q0). On prend la moitié de l'écart (62). **À écouter** : si la zabumba disparaît du mélange, remonter `kick`.
- **Jazz (ballade, valse)** : LMD est la seule source admise de la couche et il est séquencé ; moitié de l'écart pour la pédale et les toms. Les grosses caisses et caisses claires (29/44 contre 115/112 dans LMD) ne sont pas touchées : la grosse caisse « plume » des balais est un choix de métier d'A6.
- **Funk** : les toms ne jouent que dans les relances (deltas de −32 à 0) et la charleston ouverte à −19 … −1 ; les voix passent donc à 108–120 pour une moyenne mesurée de 91–94.

## Étape 2 — basse (constat 5)

### Bossa : note d'approche de l'accord suivant — corrigé

Champ : `profiles/gmd_latin_brazilian_bossa/profile.toml`, `accompaniment.bass.templates`. Cause : les trois gabarits portaient tous `pickup = { when = "bar_end", … }` (l'anticipation de la bossa sur le « et » du quatre) : la dernière note de **chaque** mesure était la fondamentale de l'accord suivant (`same_root` 1,00 dans le labo). Changer `passing.none_weight` (599) n'aurait rien changé : il règle l'approche de la note qui précède l'anticipation, pas la dernière note.

Correction : chaque gabarit existe en trois versions qui ne diffèrent que par la dernière note : anticipation de la **fondamentale** (poids 2 + 1 + 1 = 4 sur 36, 11 %), anticipation de la **quinte** de l'accord suivant (`pickup.degree = "fifth"`, poids 3 + 2 + 1 = 6, 17 %), **aucune** anticipation (poids 12 + 8 + 6 = 26, 72 % : dernière note du gabarit ou approche chromatique / diatonique de `passing`, inchangé). Les durées des gabarits sans anticipation laissent la place de l'approche (pas 14).

| approche de l'accord suivant | généré avant | généré après | LMD | RWC | WJazzD latin (proxy) |
|---|---|---|---|---|---|
| même fondamentale | 1,00 | 0,12 | 0,10 | 0,07 | 0,09 |
| quinte | 0,00 | 0,34 | 0,28 | 0,31 | 0,27 |
| demi-ton au-dessus / en dessous | 0 / 0 | 0,09 / 0,09 | 0,05 / 0,05 | 0,11 / 0,18 | 0,11 / 0,13 |
| ton au-dessus / en dessous | 0 / 0 | 0,21 / 0,12 | 0,21 / 0,10 | 0,11 / 0,07 | 0,09 / 0,06 |
| autre | 0,00 | 0,04 | 0,22 | 0,15 | 0,24 |

Écart de la métrique à la banque 4,0 (plafond ; 6,7 sans plafond) → 1,5. Distance de la couche basse **1,08 → 0,98**. Autres métriques de la basse touchées : notes par mesure 4,5 → 3,9 (LMD 3,3, RWC 4,0 ; écart 0,52 → 0,19), probabilité d'attaque par pas (écart 0,47 → 0,34), couverture des motifs 0,26 → 0,52 (écart 1,44 → 0,95) ; seules la répétition du rythme (1,77 → 2,23) et les intervalles mélodiques (0,52 → 0,93) s'éloignent. **Réserve** : l'anticipation du « et » du quatre est un idiome de la bossa ; les références MIDI ne l'attestent que sur une mesure sur dix (WJazzD aussi). 28 % de mesures anticipées est un compromis : William tranche à l'écoute.

### Pop, rock, blues shuffle : fondamentale du premier temps — **non corrigé, mesure en cause**

Le constat 5 donne la part de fondamentale au premier temps à 0,09 (pop), 0,17 (rock), 0,32 (blues) contre 0,58–0,67 dans les références. Les motifs et gabarits des trois profils jouent pourtant la fondamentale au pas 0 de **chaque** mesure (`reference = "chord_root"`, `semitones = 0`). Vérification sur les MIDI et vérités terrain des 16 graines × 48 mesures du labo (notes de basse à moins d'une noire d'une barre de mesure ; classement par `degree_class` du labo contre l'accord à l'attaque, puis contre l'accord de la barre) :

| profil | fondamentale au premier temps, mesurée comme le labo | fondamentale de l'accord **de la barre** | écart médian de la basse à la barre |
|---|---|---|---|
| `gmd_pop` | 0,08 | **1,00** | −18,6 ms |
| `gmd_blues_shuffle` | 0,32 | **1,00** | −13,0 ms |
| `gmd_rock` | 0,17 | 0,70 | −3,2 ms |
| `gmd_funk` (témoin) | 0,71 | 1,00 | −9,9 ms |
| `gmd_latin_brazilian_bossa` (témoin) | 1,00 | 1,00 | +3,6 ms |

Le labo classe chaque note de basse selon l'accord actif **à l'instant de l'attaque**. Q0 (mise en place) avance la basse sur la grosse caisse du GMD (−15 à −20 ms) : la première note de chaque mesure attaque quelques millisecondes **avant** le changement d'accord de la barre et est jugée contre l'accord précédent (`scale_step`, `chromatique`, `quinte`). Les profils sans décalage (bossa) n'ont pas l'écart. La même cause fausse l'« approche de l'accord suivant » (la première note de la mesure suivante compte comme la dernière de la mesure précédente) de ces profils. La correction demandée (« plus de fondamentales au premier temps ») ne ferait pas bouger la mesure, et le micro-timing de la basse est le constat 2, décision produit en attente : **rien n'est changé**. À signaler au labo (L3 ou L2) : juger la note contre l'accord de **son pas de grille** (ou à +50 ms de l'attaque), ou ne compter que les attaques à plus de 50 ms de la barre ; la fondamentale vraie est à 1,00 pour pop et blues contre 0,58–0,67 dans des sources dont l'accord est inféré (LMD, RWC) : si le labo corrige, la cible sera plutôt de **réduire** la part de fondamentale que de l'augmenter.

## Étape 3 — cas isolés du constat 6

| profil | champ | avant → après | mesuré (labo) avant → après | cible (sources) | écart avant → après |
|---|---|---|---|---|---|
| `gmd_rock` | `percussion.toml` : voix `crash` (note 49, vélocité 85) + coups probabilistes aux pas 0, 4, 8, 10, 12, 14 des 16 patterns de densité 1 et 2 (probabilités 0,17 / 0,08 / 0,06 / 0,05 / 0,06 / 0,07) | aucun crash → 6 coups probabilistes par pattern | 0 → 0,32 crash par mesure ; vélocité 82 | GMD 0,55, LMD 0,55, RWC 0,74 par mesure ; vélocité 85 / 93 / 99 ; probabilités par pas du GMD 4/4 droit | 3,7 → 1,9 |
| `gmd_reggae` | `profile.toml` : motifs de comping 8 (médian), 9 (dense), 10 (clairsemé), trois phrases | skank seul → coups aux pas 4 et 12 dans environ 28 % des mesures médianes, 14 % des denses, la moitié des phrases clairsemées de deux mesures sur quatre | part d'attaques hors temps 0,98 → 0,88 ; anticipations 0,29 → 0,27 ; notes fantômes 0,19 → 0,14 | hors temps 0,58 / 0,66 / 0,68 (RWC / Dubroom / LMD) ; anticipations 0,13 / 0,13 / 0,24 ; pas 4 et 12 attaqués à 0,80 / 0,82 (Dubroom), 1,14 / 1,07 (RWC), 0,60 / 0,68 (LMD) | hors temps 3,5 → 2,5 ; anticipations 4,0 → 3,5 |
| `gmd_soul` | `profile.toml` : vélocités de `accompaniment.chords.comping` et du motif par défaut, écarts à 70 × 1,4 (51–93 → 48–102, plancher 48) | — | écart type 13,3 → 17,9 ; niveau moyen 69,6 → 70,4 ; notes fantômes 0,00 → 0,03 | LMD seul : écart type 24,3 (séquencé : on ne va pas jusqu'au bout) ; notes fantômes 0,04 | écart type 4,0 → 2,7 |

Distances de la couche : rock batterie 1,42 → 1,39 ; reggae comping 1,60 → 1,56 ; soul comping 1,53 → 1,37.

Réserves :

- **Rock** : 0,32 crash par mesure, pas 0,55. Une partie des crashs du GMD tombe en fin de relance (`fills`), que la table ne place pas ; les pas faibles (4 à 14) ne sont qu'un tirage indépendant par pas. Le crash ne joue qu'aux densités 1 et 2 (la densité 0 reste le timekeeper seul).
- **Reggae** : les références attaquent aussi les temps 2 et 4 (pas 4 et 12) que le skank pur ne joue jamais ; on les ajoute dans une minorité de mesures. Un essai à poids deux fois plus forts n'améliore presque plus (hors temps 0,85, anticipations 0,27) et supprime le skank : abandonné.
- **Soul** : un premier essai (plancher à 43) faisait passer la part de notes fantômes à 0,12 (cible 0,04) ; le plancher à 48 la ramène à 0,03.

## Essais écartés

- Reggae, comping : poids 7 / 5 / 6 / 5 au lieu de 4 / 3 / 4 / 3 (distance du comping 1,555 contre 1,564 : le gain est trop faible pour ce que cela retire au skank).
- Soul, comping : plancher des vélocités à 43 (notes fantômes 0,12).

## Pas fait (hors périmètre ou à décider)

- Voicings du comping (constat 1, banque en cours d'agrandissement) et micro-timing (constat 2, décision produit) : non touchés.
- `gmd_afrocuban` : non touché (pilote P1).
- Constat 4 (répétition kick / caisse claire du jazz) : hors Q1.
- Vélocités de batterie encore éloignées et **non listées par le constat 3** (laissées) : grosse caisse et caisse claire des jazz (balais, choix de métier : 29–46 contre 85–115 dans LMD), ride du bossa (91 contre 68), charleston fermée du blues (53 contre 78 / 83), ride de la valse (49 contre 80).
- Basse de pop, rock, blues : voir l'étape 2 (artefact de mesure).

## À écouter (liens pour William ; non ouverts par l'agent)

Les profils changent de notes à graine égale (tirage de la graine d'accompagnement) : écouter plusieurs graines.

| profil | à écouter | liens |
|---|---|---|
| `gmd_rock` | crashs aux temps forts (graines à 23 et 24 crashs sur 48 mesures) | `harmonium://open?profile=gmd_rock&seed=13`, `harmonium://open?profile=gmd_rock&seed=3` |
| `gmd_latin_brazilian_bossa` | dernière note de la mesure : anticipation sur 28 % des mesures, approche chromatique / diatonique ailleurs | `harmonium://open?profile=gmd_latin_brazilian_bossa&seed=3`, `harmonium://open?profile=gmd_latin_brazilian_bossa&seed=5` |
| `gmd_latin_brazilian_baiao` | zabumba à 61 (reste-t-elle audible ?) et toms plus présents | `harmonium://open?profile=gmd_latin_brazilian_baiao&seed=3`, `harmonium://open?profile=gmd_latin_brazilian_baiao&seed=5` |
| `gmd_reggae` | coups sur les temps 2 et 4, charleston pédale et ouverte moins saturées | `harmonium://open?profile=gmd_reggae&seed=3`, `harmonium://open?profile=gmd_reggae&seed=5` |
| `gmd_soul` | comping plus contrasté (accents plus forts, fantômes plus faibles) | `harmonium://open?profile=gmd_soul&seed=3`, `harmonium://open?profile=gmd_soul&seed=5` |
| `gmd_funk` | toms de relance et charleston ouverte beaucoup plus présents (de 37 / 34 à 94 / 91) | `harmonium://open?profile=gmd_funk&seed=3`, `harmonium://open?profile=gmd_funk&seed=5` |
| `wjazzd_swing` | toms de relance plus présents (36 → 78) | `harmonium://open?profile=wjazzd_swing&seed=3`, `harmonium://open?profile=wjazzd_swing&seed=5` |
| `wjazzd_ballad` | toms et pédale de charleston plus présents | `harmonium://open?profile=wjazzd_ballad&seed=3`, `harmonium://open?profile=wjazzd_ballad&seed=5` |
| `gmd_jazz_waltz` | pédale de charleston plus présente (54 → 78) | `harmonium://open?profile=gmd_jazz_waltz&seed=3`, `harmonium://open?profile=gmd_jazz_waltz&seed=5` |

## Vérifications exécutées

- `cargo test --workspace -q --no-fail-fast` : 1108 tests passés, 2 échecs à la première exécution, corrigés : (1) `gmd_latin_brazilian_bossa_profile_tests` exigeait une anticipation sur **toutes** les mesures du bossa : le test attend désormais 15 à 45 % de mesures anticipées (fondamentale ou quinte de la basse suivante), et une approche sans cible n'est plus une erreur (seul changement de code, un fichier de test) ; (2) `check_cells::wrong_cell_length_exits_1_with_readable_error` : disque plein de la machine (`No space left on device`), repassé seul, 4 tests passés. Le golden `profile_d2_main.json` est régénéré (`HARMONIUM_UPDATE_GOLDENS=1 cargo test -p harmonium-cli profile_d2_main_note_reference`) ; seule l'étiquette `TUNING_VERSION:37` change.
- `cargo test -p harmonium --features odin` : 166 tests passés.
- `cargo test -p harmonium_bevy` : 13 tests passés.
- `cargo check -p harmonium_studio` : sans erreur.
- `harmonium_determinism/scripts/run.sh` (CLI `wasm-bindgen` 0.2.108 du cache de `wasm-pack`) : natif = wasm, 195 / 195 fichiers identiques.
- `cargo +nightly fmt --all --check` : propre. `cargo clippy -p harmonium_core --tests` : aucun avertissement sur les lignes modifiées.
- Distance : voir les tableaux ; le labo n'est pas modifié (worktree `q1-mesure` sans commit, `target/q1-distance*` hors dépôt).

# Q2 — voicings du comping et registre de la basse sur la banque agrandie (phase 021)

**Statut** : livrée le 2026-12-06 sur la même branche, même `TUNING_VERSION` 37 (branche non fusionnée). Données seulement. Rien n'a été écouté.

## Mesure et échelle

Les chiffres de la section Q1 sont **sur l'ancienne banque et l'ancienne échelle** ; ceux-ci ne leur sont pas comparables. Le labo (worktree `~/orca/workspaces/harmonium_lab/q1-mesure`, branche `wquintal/021-q1-mesure`) est rebasé sur son `main` `8853b14` (banque agrandie par L2, accord du pas quantifié, échelle par paires de styles) et reçoit le correctif de L3 `b6a7704` (cherry-pick `7202d91`) : **l'accord de puissance « 5 » n'était pas lu** (`ChordParseError`, accord sauté, mesure jugée contre l'accord précédent) ; il touche les ~50 % de mesures en « 5 » du rock. Le correctif seul, sans toucher le profil, fait passer le comping du rock de tierce 0,62 → 0,50, tension 0,32 → 0,04 (fondamentale 0,76 → 0,98), la moyenne du rock de 1,10 à 1,11 et sa basse de 1,19 à 1,26 : la tension du rock n'était pas un défaut du profil, et aucune correction de couleur n'a été faite pour lui.

« Avant » = les profils de la fin de Q1 (`73d21a7`, `git archive`), « après » = la branche, même binaire, même labo, 16 graines × 48 mesures, grille par défaut (`engine_report --profiles-dir`). Cibles : **médiane des sources à étiquette fine** (hors XMIDI, PDMX, MidiCaps : confiance plafonnée à 0,60 par le vote de L2) ; la banque restreinte à la confiance ≥ 0,90 n'est pas versionnée (≈ 20 min de calcul sur des corpus absents ici), on exclut donc ces trois sources à la main dans la lecture, et la distance elle-même est celle de la banque entière.

Critère : chaque changement réduit la distance de la couche visée sans qu'aucune couche d'aucun des 12 profils, sous aucune des deux grilles, ne s'éloigne de plus de 0,05. Pire cas mesuré : **+0,002** (`gmd_rock`, mise en place).

## Distance avant → après, par style et par couche (banque agrandie)

| style | profil | basse | comping | batterie | mise en place | moyenne |
|---|---|---|---|---|---|---|
| `swing` | `wjazzd_swing` | 0,87 | 1,78 → **1,70** | 1,28 | 0,98 | 1,23 → **1,21** |
| `ballad` | `wjazzd_ballad` | 1,46 | 1,64 → **1,52** | 1,67 | 1,19 | 1,49 → **1,46** |
| `jazz_waltz` | `gmd_jazz_waltz` | 1,02 | 1,69 → **1,60** | 1,88 | 0,88 | 1,37 → **1,35** |
| `bossa` | `gmd_latin_brazilian_bossa` | 1,02 → **0,91** | 1,20 → **1,03** | 2,14 | 0,81 → **0,79** | 1,29 → **1,22** |
| `samba` | `gmd_latin_brazilian_samba` | 1,25 → **1,20** | 1,69 → **1,65** | 1,41 | 1,10 | 1,36 → **1,34** |
| `baiao` | `gmd_latin_brazilian_baiao` | 1,68 | 1,98 → **1,87** | 1,71 | 0,87 | 1,56 → **1,53** |
| `funk` | `gmd_funk` | 1,43 | 1,46 → **1,26** | 1,43 | 0,73 | 1,26 → **1,21** |
| `soul` | `gmd_soul` | 1,30 | 1,23 → **1,18** | 1,22 | 0,45 | 1,05 → **1,04** |
| `reggae` | `gmd_reggae` | 1,50 | 1,66 | 1,40 | 1,01 | 1,39 |
| `rock` | `gmd_rock` | 1,26 → **1,10** | 1,00 | 1,42 | 0,76 | 1,11 → **1,07** |
| `pop` | `gmd_pop` | 1,14 | 1,33 | 1,46 | 0,81 | 1,19 |
| `blues_shuffle` | `gmd_blues_shuffle` | 1,29 | 1,33 → **1,23** | 1,62 | 0,47 | 1,18 → **1,15** |

Grille utilisateur de training (moyenne) : swing 1,15 → 1,13 ; ballad 1,51 → 1,47 ; valse 1,32 → 1,29 ; bossa 1,29 → 1,20 ; samba 1,37 → 1,34 ; baião 1,58 → 1,55 ; funk 1,29 → 1,23 ; soul 1,05 → 1,03 ; blues 1,15 → 1,12 ; rock 1,14 → 1,11 ; reggae et pop inchangés.

## Étape 1 — voicings du comping (constats 1 et 2)

Champs : `profiles/<id>/session.toml` (variantes du groupe `voicing`) et `profile.toml` → `accompaniment.chords.color`. Rien d'autre ne change : `voicing` par défaut, `spread`, motifs et phrases sont intacts.

**Sondage.** Chaque famille de voicings, seule (groupe `voicing` retiré, `chords.voicing` fixé), a été rendue pour chaque style ; la couche comping est mesurée à chaque fois. Sur ces grilles (accords de septième partout sauf pop, reggae, rock) :

| famille | tierce | septième | fondamentale | tierce + septième | tension | étendue |
|---|---|---|---|---|---|---|
| `close_triad` | 0,7–0,96 | 0,55–0,94 | 0,70–0,99 | 0,40–0,90 | 0,01–0,17 | 4–9 |
| `guide_tones`, `shell` | 0,80–0,99 | 0,54–0,99 | 0,00–0,04 | 0,54–0,99 | 0,01–0,60 | 6–7 |
| `drop2`, `open` | 0,71–0,95 | 0,62–0,95 | 0,63–0,95 | 0,60–0,91 | 0,04–0,63 | 7–22 |
| `rootless` | 0,80–0,94 | 0,67–0,81 | 0,09–0,12 | 0,65–0,81 | 0,29–0,50 | 12 |
| `upper_structure` | 0,65–0,83 | 0,52–0,82 | 0,12–0,34 | 0,33–0,66 | 0,06–0,46 | 6–12 |
| `fourths` | 0,45–0,75 | 0,00–0,53 | 0,08–0,44 | 0,00–0,36 | 0,72–1,00 | 5–15 |

(Plages sur les styles sondés ; sources, médiane fine, tous styles : tierce 0,41–0,66, septième 0,29–0,49, fondamentale 0,45–0,64, tierce + septième 0,15–0,38, tension 0,06–0,38, étendue 3–8.) Aucune famille ne descend à 0,2 de « tierce + septième » : les références contiennent des attaques d'une ou deux notes que les voicings à quatre sons ne produisent pas. Les familles « riches » qui s'en approchent le plus sont `fourths` et `upper_structure`, qui sont aussi des voicings de jazz moderne ; les plus larges (`drop2`, `open`, `drop3` : 12 à 22 demi-tons contre 3 à 8) et les deux à tierce + septième dans toutes les attaques (`shell`, `guide_tones`) sont celles que l'on réduit. La tension se règle surtout par `color.none_weight` (les familles `fourths`, `upper_structure`, `rootless`, `drop2` en portent par construction ; `close_triad` et `shell` presque jamais).

**Mélange retenu** (poids du groupe `voicing`) ; chaque candidat a été rendu à 16 graines, on garde celui dont la couche comping est la plus basse ; les graines tirent les familles une fois par air, donc le mélange réalisé sur 16 graines est irrégulier (écart de ±0,02 entre deux poids voisins) :

| profil | avant | après | `color.none_weight` |
|---|---|---|---|
| `wjazzd_swing` | sans fondamentale 4, notes guides 2, drop 2 2, drop 3 1, quartes 1, coquille 1 | structure supérieure 10, sans fondamentale 2, notes guides 2, coquille 2, quartes 1 | 2 → 8 |
| `wjazzd_ballad` | drop 2 3, spread 3, sans fondamentale 2, structure supérieure 1 | structure supérieure 6, quartes 3, triades serrées 2, sans fondamentale 1 | 2 → 8 |
| `gmd_jazz_waltz` | sans fondamentale 3, drop 2 2, spread 1, notes guides 1 | structure supérieure 6, quartes 3, triades serrées 2, sans fondamentale 1, notes guides 1 | 3 → 8 |
| `gmd_latin_brazilian_bossa` | notes guides, drop 2, coquille, structure supérieure, sans fondamentale (1 chacune) | triades serrées 3, quartes 2, structure supérieure 2, drop 2 1 | inchangé (2) |
| `gmd_latin_brazilian_samba` | notes guides 2, drop 2 1, sans fondamentale 1, coquille 1 | structure supérieure 3, drop 2 2, quartes 2, sans fondamentale 1, triades serrées 1 | pas de `color` |
| `gmd_latin_brazilian_baiao` | serré, drop 2, coquille, spread (1 chacune) | coquille 2, notes guides 2, serré 1 | pas de `color` |
| `gmd_funk` | notes guides 3, coquille 2, drop 2 1 | triades serrées 4, structure supérieure 3, drop 2 1 | inchangé (2) |
| `gmd_soul` | drop 2 3, coquille, notes guides, spread (1 chacune) | triades serrées 3, quartes 2, structure supérieure 2, drop 2 1 | inchangé (2) |
| `gmd_blues_shuffle` | notes guides 3, coquille 2, drop 2 1, sans fondamentale 1 | triades serrées 5, structure supérieure 3, notes guides 1 | inchangé (4) |

**Jazz** : les voicings riches sont gardés (structure supérieure, quartes, sans fondamentale) et dominent encore ; ce sont drop 2, drop 3 et spread (les plus larges) qui partent. Les sources jazz concordent avec ce choix : McKenzie (piano jazz, source de swing, ballade et valse) donne tierce + septième 0,13–0,19, étendue 0 à 4, tension 0,28–0,34, c'est-à-dire plus mince et plus colorée que le générateur ; on a gardé la couleur en `none_weight` 8 (tension 0,55 → 0,28 en swing) sans la retirer. Le « tierce + septième » du jazz reste à 0,47–0,57 (cible 0,15–0,24) : aucun voicing à quatre sons ne l'atteint.

Voicings (généré, banque agrandie, avant → après ; cibles = médiane des sources à étiquette fine) :

| style | tierce (cible) | septième | fondamentale | tierce + 7e | tension | étendue |
|---|---|---|---|---|---|---|
| `swing` | 0,80 → 0,73 (0,51) | 0,65 → 0,58 (0,34) | 0,27 → 0,28 (0,54) | 0,59 → 0,47 (0,24) | 0,55 → 0,28 (0,19) | 12 → 8 (7) |
| `ballad` | 0,93 → 0,83 (0,56) | 0,81 → 0,67 (0,34) | 0,77 → 0,39 (0,53) | 0,80 → 0,57 (0,19) | 0,57 → 0,49 (0,16) | 15 → 11 (7) |
| `jazz_waltz` | 0,95 → 0,88 (0,41) | 0,77 → 0,62 (0,29) | 0,43 → 0,29 (0,45) | 0,76 → 0,55 (0,15) | 0,50 → 0,46 (0,28) | 12 → 9 (3) |
| `bossa` | 0,85 → 0,69 (0,46) | 0,79 → 0,66 (0,36) | 0,25 → 0,51 (0,58) | 0,72 → 0,51 (0,26) | 0,34 → 0,29 (0,16) | 7 → 8 (6) |
| `samba` | 0,90 → 0,69 (0,53) | 0,78 → 0,65 (0,45) | 0,15 → 0,39 (0,47) | 0,76 → 0,51 (0,33) | 0,07 → 0,20 (0,38) | 6 → 7 (20) |
| `baiao` | 0,96 (0,56) | 0,55 → 0,54 (0,45) | 0,86 → 0,26 (0,45) | 0,54 (0,29) | 0,04 (0,06) | 15 → 6 (3) |
| `funk` | 0,87 → 0,68 (0,55) | 0,90 → 0,71 (0,46) | 0,17 → 0,52 (0,59) | 0,80 → 0,48 (0,34) | 0,32 → 0,17 (0,30) | 6 → 7 (8) |
| `soul` | 0,95 → 0,88 (0,59) | 0,94 → 0,83 (0,49) | 0,67 → 0,67 (0,60) | 0,91 → 0,73 (0,38) | 0,56 → 0,36 (0,12) | 15 → 9 (8,5) |
| `blues_shuffle` | 0,95 → 0,84 (0,66) | 0,96 → 0,86 (0,44) | 0,27 → 0,62 (0,61) | 0,92 → 0,72 (0,34) | 0,38 → 0,18 (0,10) | 9 → 8 (7,5) |

Réserves : le baião n'a qu'une référence de comping (Groove2Groove, 4 pièces) ; sa correction (étendue 15 → 6, fondamentale 0,86 → 0,26) est de faible confiance. La samba compare une étendue de 20 (RWC) et une de 6 (Groove2Groove) : on n'a pas cherché l'étendue. La tension de la ballade et de la valse reste haute (0,46–0,49 contre 0,16–0,28) : `fourths` (0,93–1,00 par construction) et `upper_structure` (0,3) pèsent dans le mélange ; `none_weight` 8 au lieu de 2 la baisse de 0,1 en swing seulement.

**Non touchés** : `gmd_pop`, `gmd_reggae` (grilles de triades : tierce + septième 0,00 contre 0,09–0,13 ; l'écart est de la septième trop rare, pas trop fréquente) ; `gmd_rock` (voir la mesure ci-dessus : les écarts de comping du rock venaient du labo ; reste la fondamentale 0,98 contre 0,64, accords de puissance = fondamentale + quinte, non réglée).

## Étape 2 — registre de la basse (constat 7)

Champs : `accompaniment.bass.{low,high,walk_low}` et motifs ou gabarits de `profile.toml`. `place_in_range` place la fondamentale dans une fenêtre `low..low+11` quel que soit `high` : élargir `high` ne change rien (vérifié sur le rock : étendue 10 pour `high` 43, 45, 48). L'étendue ne vient que des motifs (octaves, quintes) : on en augmente le poids ou on les ajoute.

| profil | champ | avant → après | étendue p5–p95 (cible : médiane fine) | médiane |
|---|---|---|---|---|
| `gmd_rock` | `bass.low/high` 28/39 → 31/42 ; poids des deux motifs denses à octave et quinte 2 → 6 | | 10 → 16 (20 ; écart 2,5 → 1,6) | 33 → 38 (36 ; écart 1,0 → 0,3) |
| `gmd_latin_brazilian_bossa` | `bass.low/high` 34/45 → 31/42 ; fondamentale du temps 3 des trois versions du gabarit 1 à l'octave (`octave = 1`) | | 11 → 17 (18 ; 1,2 → 0,5) | 40 → 36 (36 ; 0,9 → 0,2) |
| `gmd_latin_brazilian_samba` | `bass.low/high/walk_low` 35/46/33 → 32/43/30 | | 12 → 12 (15) | 40 → 38 (37 ; 0,8 → 0,3) |

Distance de la couche basse : rock 1,26 → 1,10 ; bossa 1,02 → 0,91 ; samba 1,25 → 1,20. Rock : le rock comparé aux sources a une étendue de 14 (G2G) à 23 (PDMX), médiane 20 : le gain est partiel.

**Non corrigé : les marches de jazz** (swing, ballade, valse : étendue 11 contre 14–21, WJazzD 15, FiloBass 21). La ligne de marche reste dans les douze demi-tons de la fenêtre des fondamentales : `walk_low` / `walk_high` de 28/55 et `keep_direction_weight` 4 ne changent pas l'étendue (11 aux trois essais). Il faut un changement du moteur (marche sur plus d'une fenêtre), hors périmètre des données.

Baião (étendue 16 contre 21, une seule source de 4 pièces), soul (19 contre 15 et 41), blues (18 contre 15 et 31) : sources trop éloignées entre elles ; non touchés.

## Étape 3 — durée médiane de la basse en ballade : **non touchée**

Généré 2,0 temps ; références 0,31 (LMD), 0,47 (McKenzie), 0,50 (XMIDI, étiquette faible), 0,73 (Groove2Groove) ; p75 0,98–1,12 et p90 1,5–2,0 partout. Vérification avant de toucher :

- WJazzD n'a pas de durées (basse) : la durée vient des quatre autres sources, dont **aucune n'est un contrebassiste de ballade** (LMD et XMIDI séquencés, McKenzie = main gauche de piano, Groove2Groove = Band-in-a-Box ; FiloBass n'a pas de ballade).
- La valeur 2,0 est la frontière d'une distribution bimodale : sur chaque graine, 64 noires et 64 blanches (deux temps de l'exposition et de la retombée, marche du corps) ; la médiane des notes poolées tombe sur l'un ou l'autre (1,0 à 2,0 selon la graine ; 1,5 sur 128 notes de la graine 3). Les 48 mesures de la mesure sont un chorus et demi : l'exposition à deux temps occupe 32 mesures sur 48.
- Essais : poids de l'arc `deux_temps_tenu` 2 → 1 (et `marche_tot` 1 → 3), variante d'exposition de `arc.toml` à la marche : la médiane reste 2,0 (notes par mesure 2,4 → 2,6 : le deux-temps reste majoritaire), distance de la basse 1,458 → 1,41–1,45.

Conclusion : en partie un effet de fenêtre et de médiane sur une distribution bimodale, en partie réel (la moitié des notes est tenue 2 temps, les sources en tiennent 10 %), mais les sources ne sont pas celles d'une ballade de contrebasse et le deux-temps est un choix de métier documenté du profil (exposition et retombée). Non modifié ; à reprendre si une source de contrebasse de ballade entre dans la banque.

## À écouter (liens pour William ; non ouverts par l'agent)

| profil | à écouter | liens |
|---|---|---|
| `gmd_funk` | comping en triades serrées et structures supérieures au lieu de notes guides et coquilles (le plus gros gain : comping 1,46 → 1,26) | `harmonium://open?profile=gmd_funk&seed=3`, `harmonium://open?profile=gmd_funk&seed=5` |
| `gmd_latin_brazilian_bossa` | comping en triades et quartes ; basse à l'octave au temps 3, plus grave (fenêtre 31..42) | `harmonium://open?profile=gmd_latin_brazilian_bossa&seed=3`, `harmonium://open?profile=gmd_latin_brazilian_bossa&seed=5` |
| `gmd_rock` | basse plus grave et plus mobile (motifs à octave et quinte plus fréquents en chorus denses) | `harmonium://open?profile=gmd_rock&seed=3`, `harmonium://open?profile=gmd_rock&seed=13` |
| `wjazzd_swing` | voicings en structures supérieures, plus étroits ; moins de tensions | `harmonium://open?profile=wjazzd_swing&seed=3`, `harmonium://open?profile=wjazzd_swing&seed=5` |
| `wjazzd_ballad` | structures supérieures et quartes à la place de drop 2 et spread | `harmonium://open?profile=wjazzd_ballad&seed=3`, `harmonium://open?profile=wjazzd_ballad&seed=5` |
| `gmd_jazz_waltz` | idem | `harmonium://open?profile=gmd_jazz_waltz&seed=3`, `harmonium://open?profile=gmd_jazz_waltz&seed=5` |
| `gmd_latin_brazilian_samba`, `gmd_soul`, `gmd_blues_shuffle`, `gmd_latin_brazilian_baiao` | comping plus étroit (triades, structures supérieures, quartes) ; le baião est de faible confiance (4 pièces) | graines 3 et 5 de chacun : `harmonium://open?profile=<id>&seed=3` |

## Vérifications exécutées (Q2)

- `cargo test --workspace -q --no-fail-fast` : **1110 tests passés, 0 échec** (tip `71eafbc`). Une première exécution avait quatre cibles en échec (six tests) : elles codaient en dur les fenêtres de basse et les familles de voicings d'avant Q2 (`gmd_styles_profile_tests` : fenêtre du rock 31..42 ; `gmd_latin_brazilian_bossa_profile_tests` : fenêtre 31..=42, fondamentale à l'octave au temps 3 jusqu'à 54, plus de famille garantie sans fondamentale ; `gmd_latin_brazilian_samba_profile_tests` : fenêtre 32..=43, quartes à tensions naturelles, seule la famille sans fondamentale l'évite ; `gmd_funk_neworleans_profile_tests` : drop 2, triades, structure supérieure et quartes peuvent jouer la fondamentale), corrigées dans les tests ; et `seek_to_bar_64_under_50ms` (65 ms contre 50, sur `reel_quebecois` : machine chargée, load average 25–40) a passé à l'exécution suivante.
- `cargo test -p harmonium --features odin` : 166 passés. `cargo test -p harmonium_bevy` : 13 passés. `cargo check -p harmonium_studio` : sans erreur.
- `harmonium_determinism/scripts/run.sh` : natif = wasm, 195 / 195 identiques. `cargo +nightly fmt --all --check` : propre.
- Profils non visés : `gmd_pop`, `gmd_reggae`, `gmd_afrocuban` et les trads inchangés dans cette étape (aucun de leurs fichiers n'est modifié).
