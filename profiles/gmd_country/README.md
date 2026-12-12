# `gmd_country` — accompagnement country sous une grille

Profil d'accompagnement **sous une grille d'accords** (phase 021, N1) : basse alternée fondamentale-quinte, comping de guitare ou de
piano, batterie ; cinq **sous-styles** (variantes nommées du groupe de session `sous_style`) qui règlent le tempo et les motifs de
basse, de comping et de batterie. 4/4 droit, 16 pas par mesure, aucune mélodie. Sans grille fournie : deux parties de huit mesures de
forme commune. Les fichiers sont **générés** par `specs/021-sous-styles/n1/generer.py` (voir « Régénérer »).

**Nom (principe VII).** `gmd_country` : la batterie vient du style `country` du Groove MIDI Dataset v1.0.0 (2 fichiers `beat`, 2 batteurs,
« trop peu » ; 27 relances, « juste »), comme les profils `gmd_*` de la bibliothèque. Ce n'est pas « le country » : le GMD n'en donne
que deux batteurs (un train beat à 114 BPM, un backbeat lent à 78 BPM ; seul le second est encore joué : le train beat, depuis P4, vient de la banque) ; les motifs de basse, de comping et de batterie de chaque sous-style
sont **mesurés dans la banque de référence du labo** (`country_bluegrass`, phase 021 L2), côté Band-in-a-Box de Groove2Groove (253 styles,
1 407 pièces de basse), dont l'étiquette de genre est fine (« Country Classic », « Country Ballad », « Bluegrass »…). Le nom du profil
n'est pas celui de cette source (un éditeur de logiciel d'accompagnement n'est pas une tradition au sens du principe VII ; XMIDI, la plus
grosse source de la banque, n'a qu'un genre grossier) : le GMD reste la source nommée.

## Mentions de licence

- **Groove MIDI Dataset v1.0.0** (Google LLC) — CC BY 4.0, <https://creativecommons.org/licenses/by/4.0/> : J. Gillick, A. Roberts, J. Engel,
  D. Eck, D. Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019. Les patterns du backbeat
  lent (`ballad`), les relances et le micro-timing sont des probabilités par pas et des médianes agrégées ; aucune mesure d'enregistrement.
  SHA256 de l'archive (vérifié par le labo avant toute lecture) : `651cbc524ffb891be1a3e46d89dc82a1cecb09a57c748c7b45b844c4841dcc1e`.
- **Groove2Groove** (Cífka, Şimşekli, Richard, 2020 ; Zenodo 3958000 ; sorties Band-in-a-Box de PG Music) — **CC BY-NC 4.0**, statistiques seules :
  seuls entrent dans le profil des agrégats sur 10⁴ à 10⁵ mesures par sous-groupe (part des mesures qui ont un rythme de basse, de comping ou
  de batterie d'une mesure — `x...x...` —, degrés, vélocités et durées moyens par pas, tempos nominaux, fréquence par pas) ; aucun fichier, aucune
  suite de mesures. **À trancher par le propriétaire** : la clause NC vaut pour l'usage commercial de Harmonium (MIT OR Apache-2.0) ; les
  rythmes d'une mesure en 16 pas relevés ici (noires, blanches, croches…) sont des formes triviales, mais la provenance est notée.
  SHA256 : `b4ef60b8d0cf5c510868c1b10d560432a5412f809d47f51a092582158cb41c09`.
- Aucune autre source ne fournit de valeur au profil ; LMD, XMIDI et PDMX ne servent qu'à la **mesure de distance** (voir plus bas).

Provenance chiffrée : `harmonium_lab/references/styles/country-*.json`, `references/gmd-country/`, `corpus/gmd/manifest.jsonl`,
`corpus/groove2groove/`. Compte rendu : `specs/021-sous-styles/n1-country.md`.

## Sous-styles (groupe `sous_style`)

Chaque variante règle `bpm` (plage tirée par la graine), les étiquettes de **basse**, de **comping** et de **batterie**. `sous_style` est le seul
groupe **exposé** à l'hôte (`exposed = ["sous_style"]` : sélecteur « Variante » de training, imposable par `ForceSessionVariantNamed`). Trois groupes en
dépendent par `when` (021/M1, règles de métier : aucune mesure ne dit quel kit va avec quelle ballade ; `WHEN` de `n1/generer.py`) : le kit `power`
seulement avec `contemporary`, `balais` seulement avec `two_step` et `ballad`, le comping `banjo` seulement avec `two_step`, `bluegrass` et
`train_beat`, l'énergie `fort` jamais avec `ballad`. Tonalité, basse, voicing, registre et arc restent indépendants. Une variante imposée par l'hôte
l'emporte sur sa condition. Le tempo est porté par `sous_style` (pas de groupe `tempo` séparé).

| Variante | Groupe de la banque (feel droit) | Styles / pièces de basse | Tempo (p10–p90 nominal ; plage de la variante) | Poids | Ce qui la distingue (mesuré) |
|---|---|---|---|---|---|
| `contemporary` | `Country Contemporary` (country rock, Top 40, crossover) | 64 / 588 | 90–140 (médiane 110) | 6 | basse syncopée `x.....x.x.....x.` (15 %), croches (12 %), blanches ; charleston en croches, caisse claire en 2 et 4, grosse caisse en 1, 3, 3& ; comping en croches |
| `two_step` | `Country Classic` | 50 / 198 | 100–170 (médiane 135) → 100–165 | 2 | basse en noires `x...x...x...x...` (23 %) avec quinte (39 % des pas autres que le 1) et en blanches (17 %) ; grosse caisse en 1 et 3 sous un backbeat à la caisse claire |
| `ballad` | `Country Ballad` | 44 / 203 | 70–120 (médiane 85) | 2 | basse en blanches (19 %) et en rondes (10 %), comping tenu (rondes, blanches), tempo lent ; une part du backbeat lent du GMD (78 BPM) |
| `bluegrass` | `Bluegrass` | 13 / 52 | 85–165 (médiane 140) | 1 | basse en noires (36 %) alternée fondamentale-quinte (36 % de quinte), comping en contretemps `..x...x...x...x.` (« chop », 71 % d'attaques hors temps), batterie légère (caisse claire en 2 et 4 ou en contretemps) |
| `train_beat` | styles « Train Beat » (`C_VINCE`, `C_VINCE2` : le nom long de l'éditeur dit « train beat ») | 2 / 8 | 110–135 | 1 | caisse claire en croches ou en doubles croches (9,1 coups par mesure, vélocité ≈ 45 : balais séquencés), charleston en 1 et 3, **grosse caisse** aux quatre temps (`C_VINCE`, vélocité 87) ou en 1 et 3 (`C_VINCE2`, vélocité 80), 2,87 coups par mesure ; comping en croches et doubles croches (7,4 attaques par mesure, 45 % de notes seules) ; basse du groupe `Boom Chick` `x.....x.x.....x.` (27 %) et noires (21 %) |

Plage de tempo du profil : `meter.min_bpm = 70` (ballade), `max_bpm = 165` (bluegrass), défaut 115 (médiane G2G ; LMD 106 ; GMD 78 et 114).
Les poids sont les parts de pièces des groupes, relevées pour que les petits groupes se tirent sur 16 graines (valeur de service).

**Ce qui n'est pas couvert.** Les feels ternaires du country (honky-tonk, two-beat swing, 12/8, shuffle : 334 pièces sur 1 407, soit 24 % de la banque
G2G ; LMD 26 %) changent le nombre de pas par mesure : un profil à part (D1 de la phase 021), pas une variante. La valse country (3/4) relève de
`gmd_jazz_waltz`, seul profil en 3/4.

## Basse : mesures → paramètres

Un **gabarit** (`[[accompaniment.bass.templates]]`) par motif d'une mesure vu dans au moins deux styles du groupe, part ≥ 0,8 % (10 par sous-style au plus), en
deux variantes : **fondamentale seule** et **alternance fondamentale-quinte** (`cycle`). Pour chaque motif : pas = ceux du motif (`x.`) ; durée = durée
moyenne mesurée du pas (en pas, bornée à l'écart avec l'attaque suivante) ; vélocité = vélocité moyenne mesurée du pas, écart à la moyenne du motif ×1,9
(règle de Q0, voir plus bas) ; poids = part du motif dans le groupe, en pour cent ; part de la variante alternée = 2 × la part de **quinte** mesurée aux pas
autres que le premier, au plus 100 % (une alternance pure donnerait 50 %). Fenêtre 29..43 (registre mesuré : médiane 34-36, p5 28-29, p95 41-43). Les premiers
pas jouent la fondamentale : mesuré, 72 à 78 % des premiers temps des groupes (la quinte et la tierce, 5 à 10 % chacune, ne sont pas reproduites).

| Sous-style | Motifs (part de la banque ; part de quinte aux pas suivants) |
|---|---|
| `contemporary` | `x.....x.x.....x.` 15,3 % (15 %) ; `x.x.x.x.x.x.x.x.` 12,0 % (14 %) ; `x.......x.......` 7,3 % (18 %) ; `x...............` 4,9 % ; `x.....x.x.......` 3,4 % ; `x...x...x...x...` 3,4 % |
| `two_step` | `x...x...x...x...` 23,1 % (39 %) ; `x.......x.......` 17,3 % (24 %) ; `x.....x.x.....x.` 14,5 % (21 %) ; `x.....x.x.......` 5,3 % |
| `ballad` | `x.......x.......` 18,7 % (17 %) ; `x.....x.x.....x.` 13,1 % (13 %) ; `x...............` 10,3 % ; `x.....x.x.......` 6,3 % ; `x.............x.` 4,7 % (32 %) |
| `bluegrass` | `x...x...x...x...` 36,0 % (36 %) ; `x.......x.......` 7,4 % (43 %) ; `x...x...x...x.x.` 6,2 % (30 %) |
| `train_beat` | `x.....x.x.....x.` 26,7 % (15 %) ; `x...x...x...x...` 21,0 % (40 %) ; `x.......x.....x.` 11,4 % (37 %) ; `x.......x.......` 11,0 % (39 %) |

Pas de relance (`pickup`) ni de note d'approche : la banque donne l'approche de l'accord suivant (quinte 34 %, même fondamentale 11 %, ton au-dessus ou en dessous
19 %, demi-ton 12 %), non réalisée ici.

## Comping : mesures → paramètres

Un **motif** (`comping[]`) par rythme d'une mesure vu dans au moins deux styles du groupe, part ≥ 0,8 % (12 par sous-style au plus) : attaques aux pas du motif,
durée = durée médiane mesurée (en pas, bornée à l'écart avec l'attaque suivante), vélocité = moyenne mesurée du pas (écart au motif ×1,7), poids = part en pour cent ; phrases : groove tenu
quatre mesures par motif, alternance du motif le plus fréquent avec le suivant (règles de métier : la banque ne donne pas de suites de mesures). Le comping joue toujours un voicing de
l'accord publié : le moteur ne sait pas jouer une note seule (la banque : 34 à 41 % des attaques à une note, 2,3 notes en moyenne ; ici 3 au moins) ; voicings tirés par graine :
`close_triad` 5, `fixed_triad` 2, `open` 1 (étendue médiane mesurée : 4 à 8 demi-tons ; la triade serrée y colle). `color` : triades, rarement l'extension publiée.

| Sous-style | Rythmes (part de la banque) |
|---|---|
| `contemporary` | `x.x.x.x.x.x.x.x.` 12,6 % ; `x...x.x.x...x.x.` 4,9 % ; `x...x.x...x.x.x.` 4,1 % |
| `two_step` | `x.x.x.x.x.x.x.x.` 12,7 % ; `x...x...x...x...` 6,0 % ; `x...x.x.x...x.x.` 5,0 % |
| `ballad` | `x...............` 7,7 % ; `x.x.x.x.x.x.x.x.` 6,3 % ; `x.......x.......` 5,3 % |
| `bluegrass` | `x...x...x...x...` 7,8 % ; `..x...x...x...x.` 5,4 % ; `..x...x...x..xxx` 4,0 % |
| `train_beat` | `x...x.x.x.x.x.x.` 12,4 % ; `x...x.x.x...x.x.` 10,0 % ; `x.x.x.x.x.x.x.x.` 8,4 % (groupe « Train Beat », motifs vus dans un style) |

Égrenage (strum) de la guitare, première corde sur la référence (`anchor = 0`), 7 ms vers le bas, 5 ms vers le haut : valeur de service (la banque, séquencée, n'en mesure aucune).
Les programmes de comping sont tirés par graine (**règle de métier**, vérifiés dans le `phdr` de GeneralUser GS) : guitare acier 25 (4), claire 27 (3), piano 0 (2), honky-tonk 3 (1), banjo 105 (1).

## Batterie

`percussion.toml` est **généré**. Origines : la banque (quatre sous-styles), le GMD (le backbeat lent de `ballad` et les relances ; le train beat du GMD n'est plus joué, voir « Corrections P4 ») :

| Étiquette | Origine | Ce qui est mesuré |
|---|---|---|
| `train_beat` | motifs d'une mesure du groupe « Train Beat » (2 styles, 8 pièces), vus dans **un** style (le groupe n'en compte que deux), part ≥ 0,8 % | `Sx.x.x.x.x.x.x.x.` + charleston 1 et 3 (44 %), `Sxxxxxxx...xxxxxx` (15 %), quatre autres figures de caisse claire en doubles croches (8 %) ; la caisse claire EST le timekeeper ; vélocité relative du motif (≈ 45, soit 0,47 du niveau de la voix) ; grosse caisse des mesures de la banque (`Kx.......x.......` avec la caisse claire en croches : 43 % ; `Kx...x...x...x...` avec les doubles croches : 52 %), vélocité 80–87 ; coups fantômes de caisse claire seulement au niveau 2 (au niveau 1 la mesure se répète : couverture 0,98) |
| `ballad` (20 % du poids) | GMD `country`, fichier à 78 BPM (47 mesures, un autre batteur) | grosse caisse en 0 (0,96), backbeat à la caisse claire en 4 et 12 (0,98 et 0,89), notes fantômes (0,40–0,85), charleston fermée sur les contretemps (0,60–0,72) |
| `contemporary`, `two_step`, `ballad` | motifs d'une mesure (grosse caisse, caisse claire ou cross-stick, charleston ou ride) des groupes Band-in-a-Box, vus dans ≥ 2 styles, part ≥ 0,8 %, au moins quatre attaques | forme ci-dessous ; poids = part des mesures du groupe |
| `bluegrass` | couples grosse caisse / caisse claire de `S1` du groupe (vus dans ≥ 2 pièces, part ≥ 3 % : caisse claire en 2 et 4 12,9 %, en contretemps 10,3 %, …) sur une charleston en croches (figure la plus fréquente : 37 %) ; la mesure sans coup (7,1 %) en silence | les 13 styles bluegrass ne partagent presque aucune mesure de batterie complète (≤ 2,7 %) : les motifs à quatre rôles n'existent pas, seuls les couples le permettent |

Mesuré, patterns de la banque (grosse caisse | caisse claire | charleston), part des mesures du groupe : le motif le plus fréquent de `contemporary` est la grosse caisse en 1 et 3 (`x.......x.......`, 11,2 %), caisse claire en 2 et 4, charleston en croches ;
viennent ensuite la grosse caisse en 1, 3 et 3& (9,4 %) et en 1, 2& et 3 (7,5 %). **Il n'y a pas de mesure sans grosse caisse** parmi les motifs retenus de `contemporary` et de `two_step`, 1 % dans `ballad`, 5 % dans `bluegrass`
(021/R2 : la mesure d'origine ne lisait pas la grosse caisse General MIDI 35, que Groove2Groove joue partout ; elle annonçait « 20 % de mesures sans grosse caisse » et ces mesures étaient jouées au poids mesuré : ce n'était pas la musique, c'était la mesure).
Trois niveaux : 0 timekeeper (charleston ou ride) ; 1 + grosse caisse, caisse claire et cross-stick ; 2 + charleston ouverte et notes fantômes aux pas où leur fréquence mesurée (par pas, sur toutes les mesures du groupe) atteint 0,08 (grosse caisse, caisse claire)
ou 0,06 (charleston ouverte) ; au niveau 1, fréquence ≥ 0,25 ; coup probabiliste = fréquence mesurée. Vélocités des patterns de la banque : celles des voix (`delta_velocity` 0), à part les coups fantômes (règle de métier : 0,45 de la voix pour la caisse claire, 0,75 pour la grosse caisse).
Relances : les trois groupes de relances du GMD `country` (1 mesure en 0 : 18 fichiers ; 1 mesure en 8 : 5 fichiers ; 2 mesures : 2 fichiers ; seuil de L2 relâché de 3 à 2 fichiers), copiées pour chaque étiquette sauf `bluegrass` (batterie légère, sans relance).
`fills_none_weight` (24) : valeur de service. Kits (règle de métier) : standard 0 (3), room 8 (2), balais 40 (2), power 16 (1).

Micro-timing (A6, Q0) : décalage par voix = médiane du GMD country (kick −0,126 pas, caisse claire −0,135/−0,098, charleston −0,101/−0,160, au tempo par défaut 115), `jitter` 0,06 pas (Q0 : l'écart intra-fichier du GMD ; l'écart des
deux fichiers mêle deux batteurs) ; basse sur la grosse caisse, accords sur la moyenne caisse claire et charleston, `jitter` 0,02 ; vélocités bornées à 32..118.

## Grilles par défaut : provenance et droits

Quand l'utilisateur ne fournit pas de grille, le profil joue la partie A puis la partie B (8 mesures chacune ; une boucle par partie est tirée par air selon la graine et les poids, un tirage par chorus). Les grilles sont des
**progressions d'accords de forme commune** de trois et quatre accords (**règles de métier**, aucune mesure), relatives à la tonique, pas copiées d'une partition ni d'une œuvre. Le Compendium du US Copyright Office (§802.5(A), éd. du
2021-01-28) range les « chord symbols based on standard chord progressions » parmi le matériau non protégeable (*common property*) ; aucune œuvre n'est reproduite, aucune n'est nommée.

| Partie | Poids | Progression |
|---|---|---|
| A | 3 | I IV I V I IV V I |
| A | 2 | I I IV IV I I V I |
| A | 2 | I vi IV V (deux fois) |
| A | 1 | I V IV I (deux fois) |
| B | 3 | IV IV I I V V I I |
| B | 2 | I IV V IV I IV V I |
| B | 2 | vi IV I V (deux fois) |
| B | 1 | I iii IV V (deux fois) |

## Habillage par graine

`session.toml` : 151 200 habillages possibles (5 sous-styles × 7 tonalités × 5 comping × 3 basses × 4 kits × 3 voicings × 2 registres × 3 énergies × 4 arcs). Le tempo de l'hôte (`SetBpm`), son swing et son `[fixed_tonality]` gagnent
sur la variante ; training remplace la grille et la tonalité, pas le reste.

| Groupe | Variantes (poids) | Origine |
|---|---|---|
| `sous_style` | `contemporary` 6, `two_step` 2, `ballad` 2, `bluegrass` 1, `train_beat` 1 | plages de tempo **mesurées** (centiles 10 et 90 nominaux du groupe) ; poids : parts de pièces, relevés pour les petits groupes |
| `tonalite` | sol 3, do 3, ré 3, la 3, mi 2, fa 1, si♭ 1 (ionien) | règle de métier (tonalités de guitare) |
| `comping` | acier 25 (4), claire 27 (3), piano 0 (2), honky-tonk 3 (1), banjo 105 (1) | règle de métier |
| `basse` | acoustique 32 (3), doigts 33 (3), médiator 34 (2) | règle de métier |
| `kit` | standard 0 (3), room 8 (2), balais 40 (2), power 16 (1) | règle de métier |
| `voicing` | triades serrées 5, triades fixes 2, ouvert 1 | étendue médiane mesurée |
| `registre`, `energie` | normal 4 / haut 1 ; doux, normal 2, fort | règle de métier |
| `arc` | défaut 3, `orchestre` 2, `direct` 1, `montee` 1 | règle de métier |

Programmes General MIDI (0-based) de GeneralUser GS, banque 0, kits de la banque 128 : **tous vérifiés dans le `phdr`** (25 Steel Guitar, 27 Clean Guitar, 0 Grand Piano, 3 Honky-Tonk Piano, 105 Banjo, 32 Acoustic Bass,
33 Finger Bass, 34 Pick Bass ; kits Standard 1, Room, Brush, Power). Aucune zone Odin.

## Arc

`arc.toml` (valeurs de service) : exposition douce, corps à l'intensité du profil (une variante plus forte avec un break d'une mesure), sommet (stop-time sur deux mesures), retombée au dernier chorus (stop-time). **L'arc ne nomme aucune étiquette** de comping, de batterie ni de basse : celles du sous-style (session) régissent toute la session ; il règle l'intensité, la densité, les breaks et la retombée. **Il ne fixe jamais `percussion_density`** (ni les arcs nommés de `session.toml`) : une variante d'arc qui le fixe remplace le niveau de batterie demandé par l'hôte et rend inopérant le cadran Batterie (`SetPercussionDensity`, constaté par training : 9,8 attaques par mesure aux trois crans). Le niveau (0 timekeeper, 1 ossature, 2 notes fantômes et charleston ouverte) vient du cadran, modulé par `intensity` et `density` ; test : `le_cadran_batterie_de_l_hote_change_le_nombre_d_attaques_sous_chaque_arc_et_sous_style`.

## Mixage

Niveaux de `gmd_pop` : aucun recalage LUFS propre au country (guitare à la place du piano) ; réglage de service, à écouter.

## Distance à la banque (021, L3)

Banc `make styles-distance`, 16 graines × 48 mesures, hors ligne, même banque (`references/styles` de `main` du labo, L2/L3, échelle par paires de styles) pour les deux profils ; 1,0 = distance typique entre deux styles de la banque.

| Profil | basse | comping | batterie | mise en place | **moyenne** | grille utilisateur |
|---|---|---|---|---|---|---|
| `gmd_country` (référence `country_bluegrass`) | 1,30 | 1,22 | 1,00 | 0,84 | **1,09** | 1,15 |
| `gmd_pop` (référence `pop`) | 1,16 | 1,34 | 1,49 | 0,83 | **1,20** | 1,25 |

Détail par source et par métrique : `references/styles-distance/gmd_country.json` (labo) et `specs/021-sous-styles/n1-country.md`.

## Variété entre graines et entre chorus

Entre graines : le sous-style, la tonalité, le comping, la basse, le kit, le voicing, le registre, l'énergie, l'arc, les gabarits de basse (85) et motifs de comping (56) tirés par poids, les patterns de batterie (41 par niveau) et leurs phrases (135). Entre chorus : l'arc
(intensité, niveau de batterie, breaks, stop-time), une grille par chorus (`tour_variants`).

## Limites

- **Un seul éditeur** (Band-in-a-Box) et des pièces **séquencées** pour la basse, le comping et la batterie de la banque ; le GMD n'a que deux batteurs country (« trop peu », seuil de L2 : 3 fichiers et 60 mesures).
- Les feels ternaires du country (24 % de la banque) ne sont pas couverts (autre nombre de pas : profil à part) ; la valse country passe par `gmd_jazz_waltz`.
- **Comping : une note seule et les dyades** (34 à 41 % des attaques mesurées) ne sont pas jouées (au moins une triade) ; tierce et fondamentale présentes dans 100 % des attaques contre 50 à 70 % dans la banque ; pas de comping « boom » (note de basse du comping) distinct de la basse.
- **Vélocités** : la banque est séquencée (vélocités de style, dispersion des pièces entre elles) ; l'écart des vélocités à la moyenne du motif est étiré (×1,9 basse, ×1,7 comping) comme Q0 pour tenir un écart-type par graine plausible (règle de métier).
- La basse joue la fondamentale au premier temps (72–78 % mesuré dans la banque) ; pas de note d'approche ; pas de basse sur la quinte au premier temps.
- Mesures sans grosse caisse : 0 % de `contemporary` et de `two_step`, 1 % de `ballad`, 5 % de `bluegrass` (banque remesurée en 021/R2 ; la première mesure annonçait 20 %, 16 % et 7 % : défaut de mesure du labo, la grosse caisse GM 35 n'était pas lue).
- Groupes de session : `kit`, `energie` et le banjo sont couplés à `sous_style` par `when` (règles de métier) ; tonalité, basse, voicing, registre et arc restent indépendants (un banjo au piano fixe, une basse au médiator sous une ballade : possibles).
- Le bluegrass réel se joue souvent sans batterie (règle de métier ; 37 pièces sur 52 de la banque ont une piste de batterie) : la variante joue la batterie légère des styles qui en ont une ; une variante sans batterie demanderait de pouvoir taire les pistes de percussion par variante.
- Mixage non calé ; `fills_none_weight`, poids du GMD dans `ballad` (20 %) et du sous-style (parts de pièces) : valeurs de service.

## Régénérer

```sh
cd <labo> && make country-measures                      # references/styles/country_*_{straight,ternary}.json, country-motifs.json
<labo>/.venv/bin/python specs/021-sous-styles/n1/generer.py --lab <labo>   # tous les fichiers du profil, ce README excepté
```

Le script lit les JSON du labo et le GMD (cache vérifié) ; `specs/021-sous-styles/n1/mesures.json` garde les poids et parts de quinte retenus pour la basse. Ce README est écrit à la main : à mettre à jour avec le script.

## Corrections P4 (`train_beat`, `TUNING_VERSION` 40)

Phase 021, boucle d'évaluation (`specs/021-sous-styles/boucle-evaluation.md`) ; compte rendu `specs/021-sous-styles/p4-train-beat.md`.

- **Référence corrigée (labo).** Le groupe `Boom Chick` de la banque (Chet Atkins, Judds, « Contemporary Country Brushes ») n'était pas un train beat : pas de caisse
  claire en doubles croches. La référence du sous-style est désormais `country_train_beat_straight` : les styles dont le nom long dit « train beat » (`C_VINCE`,
  `C_VINCE2` ; `NR_DIRK+` est classé rock par L2, exclu), 8 pièces, une source (Groove2Groove, séquencé aux balais) — mince, dit tel quel.
- **Batterie.** Motifs du groupe « Train Beat » (caisse claire en timekeeper, grosse caisse, charleston en 1 et 3, vélocité mesurée du rôle), coups fantômes seulement au niveau 2 de densité ; le train beat du GMD
  (114 BPM, un batteur : caisse claire à ≈ 96) est retiré de `train_beat` : ce niveau n'existe pas dans la référence (44,5), et le juge L4 entendait le kit comme gênant (retirer le kit faisait monter P(Country)).
  Les relances du GMD restent. **021/R2** : P4 avait écrit « sans grosse caisse » sur une mesure qui ne lisait pas la grosse caisse GM 35 ; la référence remesurée joue **2,87 coups par mesure** (vélocité 84,8 ;
  `C_VINCE` aux quatre temps dans 92,5 % de ses mesures, `C_VINCE2` en 1 et 3 dans 92,3 %), la grosse caisse est revenue au niveau 1 de densité à ces pas et à ces vélocités (le train beat humain du GMD n'était pas faux sur ce point).
- **Comping** depuis le même groupe (1,68 → 1,34). **Basse** inchangée (celle de `Boom Chick`) : calée sur le groupe « Train Beat », elle s'en éloignait (0,67 → 0,76).
- Les quatre autres sous-styles : MIDI identiques (16 graines × 32 mesures).
- **Limites.** 8 pièces d'un éditeur ; le train beat de la banque est joué aux balais (vélocité ≈ 45) quel que soit le kit tiré (le kit `balais` n'est pas imposé à `train_beat`) ; à écouter.
