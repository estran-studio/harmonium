# Profil `gmd_afrocuban` (phase 019, B3)

Accompagnement afro-cubain en 16 pas droits sous une grille d'accords : clave son 3-2 / 2-3 tirée par air, montuno
(comping), tumbao (basse), section rythmique latine (congas, cloche, bongos, timbales, shaker, maracas, güiro) et kit.
Fait pour training : l'utilisateur fournit sa grille, le profil joue dessous ; sans grille, une banque de boucles de seize
mesures tirées par la graine. Aucune piste `Melody`. Tout sonne avec GeneralUser GS (programmes GM, kits de la banque
128), sans Odin. `session.toml` habille chaque graine (tempo, tonalité, instruments, voicings, kit, registre, énergie,
arc).

**Depuis la phase 021 (P1), le profil joue cinq sous-styles** (`son`, `cha_cha`, `bolero`, `mambo`, `songo`), imposables par
l'hôte, et une clave imposable : voir « Sous-styles » plus bas. Ce qui précède décrit le **`son`**, l'existant de 019 et de
Q0 ; les autres sous-styles ont leurs propres banques.

Le nom est celui de la source qui définit le style (principe VII) : le style `afrocuban` du Groove MIDI Dataset. Cette
source ne contient **aucune percussion latine** (kit électronique Roland TD-11, dix batteurs au total, un ou deux pour
ces fichiers) : ce que le profil dit de la **clave, du montuno, du tumbao, des congas, de la cloche** n'est mesuré dans
aucune source ouverte ; c'est un **idiome traditionnel écrit en règles de métier**, dit tel dans `profile.toml`, dans
`percussion.toml` et ici. WJazzD `rhythmfeel = LATIN` n'est **pas du salsa** (hard bop et cool sur rythme latin ; la
base ne distingue ni bossa, ni samba, ni afro-cubain) : le tumbao n'y est pas « mesuré » (les croches de basse n'y sont
pas observables).

**Statut juridique des idiomes.** La clave, le montuno et le tumbao sont des formules rythmiques traditionnelles, écrites
ici de mémoire de métier, sans partition ni enregistrement. Aucune source ouverte ne les fournit (`harmonium_lab
references/l2-ingestion.md` § 5, recherches du 2026-11-02) et le statut juridique d'un idiome rythmique n'a pas été
vérifié : il relève du propriétaire.

## Provenance et droits

| Couche | Source | Licence | Mention (aussi dans `[meta] corpus`) |
|---|---|---|---|
| Kit : probabilités par pas, vélocités relatives, micro-timing | Groove MIDI Dataset v1.0.0 : `afrocuban` 4-4 droit (1 fichier `beat`, 98 mesures, 1 batteur, « trop peu ») et `afrocuban/rhumba` 4-4 droit (1 fichier, 103 mesures, 1 batteur, « trop peu »). SHA256 de l'archive vérifié par le labo avant toute lecture : `651cbc52…1dcc1e` | CC BY 4.0 | Gillick, Roberts, Engel, Eck, Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019 ; Groove MIDI Dataset v1.0.0, Google LLC, CC BY 4.0 |
| Relances : queue des fills | GMD `afrocuban/rhumba` : 18 fichiers `fill`, 1 batteur (« juste ») | CC BY 4.0 | idem |
| Tempos | GMD `afrocuban` (3 fichiers : 105 droit, 105 et 128 ternaires) et `afrocuban/rhumba` (110) | CC BY 4.0 | idem |
| Basse : registre, approche avant un changement | Weimar Jazz Database v2.1, `rhythmfeel = LATIN` : 27 solos, 23 avec mesures valides, 1 639 mesures, 40,0 min (« assez ») | ODbL 1.0 (contenus DbCL 1.0) | « Contains information from the Weimar Jazz Database (Jazzomat Research Project, HfM Weimar), which is made available here under the Open Database License (ODbL); individual contents under the Database Contents License (DbCL 1.0). » (ODbL §4.3) |
| Sous-styles `cha_cha`, `bolero`, `mambo`, `songo` (021) : tempos, motifs x/. de basse et de comping, probabilités par pas du kit | Groove2Groove (sorties Band-in-a-Box, Zenodo 3958000 ; 4 à 60 pièces par sous-style), LMD et LMD clean, archives MIDI (MIDIMAN, MIDI Collection), GMD `latin/brazilian-songo` (5 fichiers, 449 mesures, 2 batteurs), IEMP (tempo et rythmes du son, statistiques seules) ; classement et mesures : `harmonium_lab references/styles/afrocuban-sous-styles.md` | CC BY-NC 4.0 (Groove2Groove), CC BY 4.0 (LMD compilation, GMD), droits des œuvres incertains (LMD, archives), CC BY-NC-ND 4.0 (IEMP, statistiques) | mention dans `[meta] corpus` ; agrégats seulement, **statut des sources NC à confirmer par le propriétaire** |
| Clave, montuno, tumbao, congas, cloche, bongos, timbales, shaker, maracas, güiro, phrases alignées, grilles, arc, habillage, mixage | Règles de métier écrites pour ce profil | — | Idiomes traditionnels, aucune source ouverte ; statut juridique : propriétaire |

Aucune note de solo, aucune ligne de basse, aucune mesure d'un enregistrement n'est copiée : seuls des agrégats
(probabilités par pas, comptes, centiles) servent. Les fichiers MIDI du GMD ne sont pas dans le dépôt. Mesures du labo :
`harmonium_lab/references/gmd-afrocuban/`, `references/wjazzd-latin/`, `references/l2-ingestion.md`.

**Ce qui est retenu du GMD, et pourquoi.** `afrocuban` droit (98 mesures) et `afrocuban/rhumba` droit (103 mesures,
18 fills) : seuls fichiers en 16 pas droits, la grille du profil. `afrocuban` ternaire (2 fichiers, 178 mesures) et
`afrocuban/bembe` (ternaire, 104 mesures et 29 fills, dont 28 ternaires) ne sont **pas rabattus** sur 16 pas : une grille
de triolets est une autre grille (`steps_per_bar = 12`, `[swing]`), donc un autre profil. `afrocuban/calypso` n'est pas un
style cubain demandé. Ni le ternaire ni le bembé ne sont donc représentés (voir « Limites »).

## Mesure → valeur

| Paramètre | Valeur | Mesure source (commande) | Effectif, fiabilité |
|---|---|---|---|
| `steps_per_bar`, `default_swing_ratio` | 16 pas, 0,5 | rapport de swing 0,5 (p10 à p90) ; `grid_fit.within_quarter_step` 0,779, écart moyen à la grille 0,1727 pas. `jq '.styles.afrocuban.groups["4-4:straight"].beat \| {swing_ratio, grid_fit}' references/gmd-afrocuban/measures-drums.json` | 1 fichier, 98 mesures, 1 batteur, « trop peu » |
| `default_bpm` | 105 | médiane 105 du groupe droit. `jq '.styles.afrocuban.groups["4-4:straight"].beat.bpm.p50'` | idem |
| `min_bpm`, `max_bpm` | 105, 128 | `afrocuban` ternaire : moyenne 116,5, p10 107,3, p90 125,7 sur deux fichiers, soit 105 et 128 (`jq '.styles.afrocuban.groups["4-4:ternary"].beat.bpm'`) ; rhumba 110 | 3 fichiers `afrocuban`, 1 fichier rhumba |
| Variantes de tempo | 105, 110, 128 | les trois tempos mesurés des fichiers du style (voir « Habillage ») | idem |
| Kit : grosse caisse | pas 3 (0,93) et 11 (0,84) ; 6 (0,26), 14 (0,35) | `jq '.styles.afrocuban.groups["4-4:straight"].beat.per_step.kick'` ; rhumba : 3 (0,65), 6 (0,57), 11 (0,43), 0 (0,29) | « trop peu » |
| Kit : charleston pédale | pas 0, 4, 8, 12 (0,68 à 0,70) et 2, 6, 10, 14 (0,41 à 0,45) | `…per_step.hat_pedal` | « trop peu » |
| Kit : ride, caisse claire, cross-stick, toms | ride pas 0 (0,52), 8 (0,44) …, caisse claire pas 9 (0,50), 10 (0,44), 7 (0,41) …, cross-stick du rhumba pas 0, 3, 7, 10, 12 (0,37 à 0,42), tom aigu pas 14 (0,31) | `…per_step.<rôle>` ; la médiane de vélocité de la caisse claire est 29 (fantôme) | « trop peu » |
| Seuils par densité | densité 0 : pédale ≥ 0,6, grosse caisse ≥ 0,6 ; 1 : pédale ≥ 0,4, grosse caisse ≥ 0,4, ride ≥ 0,4, caisse claire ≥ 0,4 ; 2 : plus de coups (grosse caisse ≥ 0,25, ride ≥ 0,3, charleston fermé et cross-stick ≥ 0,25, tom ≥ 0,3) | seuils de service dans `gmd_afrocuban_generer.py` (`SEUILS`) ; la probabilité mesurée d'un pas est conservée comme `probability` du coup quand elle est < 0,9 | |
| `performance.tracks.Percussion*` | grosse caisse hors temps −0,175 ; pédale −0,175 ; ride −0,108 / −0,175 ; caisse claire −0,175 / −0,167 ; tom −0,042 / −0,133 ; cross-stick −0,108 / −0,158 pas | médiane du décalage à la grille par rôle, sur le temps et hors du temps ; neutre au-delà de ±0,2 (borne de l'A6 : grosse caisse sur le temps −0,204, pédale hors temps −0,242). `jq '.styles.afrocuban.groups["4-4:straight"].beat.micro_timing'` | « trop peu » |
| Relances | 4 (densités 1 et 2 × `medium` et `dense`) : pas 13 (grosse caisse 0,17, tom aigu 0,44), pas 14 (caisse claire 0,28, tom grave 0,17) | queue des 18 fills rhumba : dernier coup au pas 13 (p10) à 14 (p90), premier coup médian au pas 5, une mesure touchée dans les 18. `jq '.styles["afrocuban/rhumba"].groups["4-4:straight"] \| {fill_position, fill: .fill.per_step}'` ; seuls les pas ≥ 13 de probabilité ≥ 0,15 sont gardés (la clave est jouée jusqu'au pas 12) | 18 fichiers, 1 batteur, « juste » |
| Basse : registre | fondamentale et quinte entre 35 et 46 (`low`, `high`), étendue des passages 28..53 (`walk_low`, `walk_high`) | WJazzD LATIN : hauteur de basse p1 31, p50 40, p99 50, étendue 28..53 (`jq '.groups.all.register' references/wjazzd-latin/measures-bass.json`) ; rendu mesuré : p1 36, p50 41, p99 46, étendue 35..46 (`mesures_latin.py basse`, voir « Basse contre WJazzD LATIN ») | 1 639 mesures, 23 solos, « assez » |
| Basse : approche | `passing` : aucune 60, chromatique 22, degré de gamme 19 | WJazzD LATIN, temps 4 avant un changement à la barre : aucune 60 % [51–66], chromatique 22 % [17–26], diatonique 19 % [11–29] | 1 205 événements, 22 solos |
| Chorus | 16 mesures, 5 chorus par air | WJazzD LATIN : chorus conservés de 8 mesures (31), 16 (9), 24 (9), 32 (9), autres (11) ; 16 mesures est la longueur des boucles écrites (deux demi-boucles de 8 pour deux d'entre elles) | 69 chorus |
| Rythme harmonique | un changement par mesure au plus, sur la barre | WJazzD LATIN : 87 % [79–93] des mesures à un accord, changement au temps 3 dans 15 % des cas ; les boucles du profil ne changent qu'à la barre (voir « Limites ») | 1 639 mesures |
| `mix.tracks` | accords −16,9 dB, basse −19,1 dB, percussion −10,4 dB (les deux pistes), maître +25 dB | LUFS intégrés en solo, graines 1 et 2, 48 mesures (voir « Mixage ») | |

Valeurs de **métier**, aucune mesure (listées dans les commentaires de `profile.toml` et de `percussion.toml`) : la clave,
les motifs de montuno et leurs phrases, les gabarits de tumbao, toutes les voix latines et leurs motifs, les grilles par
défaut, l'arc, l'habillage, le mixage.

## Ce que le profil joue

- **Clave** : son, cycle de deux mesures, `[clave] direction = "either"` : 3-2 ou 2-3 tiré une fois par air (16 graines :
  les deux sens sortent). Mesure « trois » : voix `claves` (GM 75) aux pas 0, 6, 12 ; mesure « deux » : pas 4, 8. Chaque pattern de
  batterie porte la clave ; les phrases de batterie (`clave = "three" | "two"`) et de comping sont alignées : une phrase ne
  commence que sur une mesure de son côté, d'un chorus à l'autre (seize mesures, cycle de deux).
- **Grilles** (relatives à la tonique, aucune œuvre nommée, D4 aucune réharmonisation) : depuis 021/H2, une **banque de boucles
  de seize mesures par sous-style** (3 à 4 boucles, étiquette = nom du sous-style, `harmony = [{ tag }]` dans la variante
  `sous_style`) ; **chaque chorus tire sa boucle** dans la banque (le flux est dérivé de la graine de l'air et du numéro du
  chorus : seek et rejeu identiques). Formes : `son`, `mambo`, `songo` en *cuerpo* de huit mesures (chanson) puis *montuno* de
  huit mesures (vamp sur deux à quatre accords) ; `bolero` et `cha_cha` en chansons de quatre phrases de quatre mesures (`V7→I`,
  `I→I7→IV`, `IIm7→V7→I`, dominantes secondaires `III7`/`VI7`/`II7`, `IVm`, minor `Im→IVm→V7`), le cha-cha avec une variante à vamp.
  Valeurs **mesurées** (H1, `harmonium_lab references/styles/harmonie/`) : part de mineur de chaque sous-style (son 36–37 %,
  bolero 29 %, cha-cha 43 %, mambo 33–45 %), suites d'accords les plus vues, accords distincts sur seize événements, part de vamp ;
  **règles de métier** (aucune source ne donne la durée d'un accord ni la forme) : un accord par mesure, deux mesures pour un accord
  de repos, la forme cuerpo + montuno, les poids ; le **songo** n'a aucune source d'harmonie (boucles du son avec plus de vamp).
  Une grille posée par l'hôte (training) remplace la banque (les étiquettes n'y désignent rien, elles sont ignorées).
  Le mode tiré par la session est une étiquette : les accords ne dépendent pas de lui.
- **Comping : montuno** (piano 0 ; piano électrique 4, guitare nylon 24 en variante ; voicing `drop2`, famille tirable) : douze
  motifs d'une mesure, quatre par étiquette `sparse` / `medium` / `dense`, deux par côté de clave ; guajeo syncopé autour des
  pas 0, 6, 12 côté « trois » et 4, 8 côté « deux » ; les attaques du pas 14 sont anticipées (`anticipate`) ; les notes fantômes
  de la version `dense` sont des coups probabilistes. 42 phrases de 2 et 4 mesures alignées sur la clave (dont une
  mise en place `part_end` par étiquette et par côté). Couleur (`color`) et dérive de registre (`register_drift`) varient les
  voicings d'une graine et d'un chorus à l'autre.
- **Basse : tumbao** (basse acoustique 32 ; aux doigts 33, fretless 35 en variante) : quatre gabarits, `templates` : attaques aux
  pas 6 et 12, le un joué, anticipation du changement d'accord au pas 14 (`pickup`, `when = "bar_end"`, la basse de l'accord de la
  mesure suivante) ; un gabarit sans anticipation, au temps 4 libre, où une note de passage (60 / 22 / 19, WJazzD LATIN) peut
  approcher le changement. La basse arrive sur la basse publiée à chaque changement.
- **Section rythmique latine** (kit GM de GeneralUser GS, banque 128, programmes 0, 8, 16, 32 et 40 : les touches 56, 60 à 66, 70, 73 à 75 et 82 y
  sont toutes, lues dans `GeneralUser-GS.sf2` avec les fonctions de `a6-roles-latins-sf2.py`) : `PercussionLow` : congas sourde 62 (pas 4, 12), ouverte 63 (6, 14), grave 64 (0, 8), timbale grave 66
  (probabiliste, dense) ; `PercussionHigh` : claves 75, cloche (cloche de ride 53 dans le corps, cowbell 56 au sommet),
  bongos 60 (aigu) et 61 (grave), timbale aiguë 65, shaker 82 (croches), maracas 70, güiro 73 / 74 (dense). Chaque motif existe en
  deux versions, une par côté de clave (la cloche accentue le pas 6 côté « trois », le pas 14 côté « deux »).
- **Kit** (grosse caisse, charleston pédale, ride, caisse claire, cross-stick, toms ; MESURÉ) : 36 patterns = 3 densités × 3
  étiquettes × 2 kits (« afrocuban » et « rhumba ») × 2 côtés de clave ; 72 phrases de batterie de deux mesures ; 4 relances
  (densités 1 et 2 × étiquettes `medium` et `dense`, `part_end`, `start_step = 13`).
- **Arc** (cinq chorus par air, nombre connu) : exposition (comping et batterie `sparse` : clave, congas, doux), deux chorus de
  corps (`medium`, parfois `dense` pour le comping : cloche de ride, shaker, un break du comping à mi-chorus ou des accords et
  de la basse avant le chorus suivant), sommet (`dense` : cowbell, bongos, güiro, timbales, plus fort, stop-time sur les deux
  dernières mesures une fois sur deux), retombée (`sparse`, doux, stop-time sur le un des deux dernières mesures). Au-delà de cinq
  chorus : sommet puis corps et sommet en boucle.

## Habillage par graine et sous-styles (`session.toml`, A2, D6, phase 021)

Un tirage par groupe, onze groupes ; deux groupes ne règlent jamais le même champ. Deux groupes sont **exposés** à l'hôte
(`[session] exposed = ["sous_style", "clave"]`) ; quatre autres dépendent du sous-style (`when`) : chacun garde, pour tout
sous-style, au moins une variante tirable (vérifié au chargement), et une variante imposée l'emporte même hors de sa
condition.

| Groupe | Variantes | Dépend de `sous_style` | Source |
|---|---|---|---|
| `sous_style` (exposé) | `son` (poids 6), `cha_cha`, `bolero`, `mambo`, `songo` (poids 1) | — | L1 ; `son` majoritaire pour que le défaut reste proche de l'existant (60 % des graines) |
| `clave` (exposé) | `trois_deux`, `deux_trois` (poids 1), `au_hasard` (poids 2 : le sens se tire par air, comme avant) | non | métier ; seul le `son` joue la clave, les autres sous-styles l'ignorent |
| `tempo` | `son_pose` 105–128, `son_anime` 129–170 ; `cha_cha` 112–135 ; `bolero` 80–110 ; `mambo_lent` 120–145 (poids 3), `mambo_vif` 175–200 (poids 2) ; `songo` 105–130 | oui, une plage par sous-style | L1 § 6 (BPM en noires) |
| `tonalite` | do, ré, fa, sol, la, si bémol (ionien) | non | métier ; **sans `[fixed_tonality]`** : la variante prime |
| `comping` | piano 0, piano électrique 4, guitare nylon 24 | non | métier |
| `basse` | contrebasse 32, aux doigts 33, fretless 35 | non | métier |
| `kit` | standard 0, room 8 ; `power` 16 (son, mambo, songo) ; `jazz` 32 (son, cha_cha, bolero, songo) ; `balais` 40 (bolero) | oui | métier (kits de GeneralUser GS) |
| `voicing` | `close_triad`, `drop2`, `rootless`, `open` | non | métier |
| `registre` | normal (poids 2), grave (comping une octave plus bas) | non | métier |
| `energie` | `tres_doux` ×0,7 (bolero) ; `doux` ×0,85 ; `soutenu` ×1,15 / ×1,1 ; `fort` ×1,3 / ×1,2 (mambo) | oui | métier |
| `arc` | `classique` et `orchestre` (son) ; un arc nommé par autre sous-style ; `mambo_cuivres` (cuivres 61 au sommet) | oui | métier |

Le sous-style règle aussi les **étiquettes** de comping, de batterie et de basse (`comping`, `percussion`, `bass` de la
variante) ; l'arc nomme celles de chaque chorus (`<sous_style>_sparse`, `_medium`, `_dense`), les mêmes trois niveaux que
l'arc par défaut. Imposer un groupe exposé : `ForceSessionVariantNamed { group = "sous_style", name = "bolero" }`, dans le
REPL `variant sous_style bolero`, à l'export `harmonium-cli --export … --force-variant sous_style=bolero` (répétable : `--force-variant clave=deux_trois`).

**Étendue de tempo.** `meter.min_bpm..max_bpm` passe de 105–128 à **80–200** : les bornes sont les plages des sous-styles. Le
GMD ne joue ce style qu'à 105–128 (exercices de batterie au métronome) ; les sources de sous-style vont de 91 à 235 BPM
(`harmonium_lab references/styles/afrocuban-sous-styles.md` § 3 et 6, comptage en noires ; le comptage à la blanche donne la
moitié). Le tempo suit l'arousal de ± 4 BPM comme avant, sans écrêtage aux bornes.

**Limite connue.** Une boucle de grille ne dépend pas de la tonalité tirée : le mode (ionien) n'est qu'une étiquette, aucune
boucle n'est mineure par le mode.

## Sous-styles (phase 021, P1)

Les valeurs viennent des mesures du labo (`harmonium_lab references/styles/afrocuban_<sous_style>.json`, tâche L1) ; ce qu'elles
ne donnent pas est une règle de métier. `profile.toml` et `percussion.toml` portent les banques ; `specs/021-sous-styles/p1/construire.py`
les écrit entre des marqueurs `# p1:début` / `# p1:fin` (à relancer, il est idempotent).

| Sous-style | Basse (gabarits, motifs x/. mesurés) | Comping | Batterie (kit : probabilités par pas, médiane des sources) et percussion latine | Mesuré / métier |
|---|---|---|---|---|
| `son` | les quatre gabarits de 019 (tumbao anticipé, le un joué) | les douze motifs de 019 (montuno aligné sur la clave) | patterns de 019 (kits « afrocuban » et « rhumba » du GMD, clave son) | l'existant : L1 mesure un son plus rapide (136–212 BPM, humain) que 019 (105–128) et un tumbao sans le un ; contradiction entre G2G et IEMP (humain), donc **l'existant est gardé** |
| `cha_cha` | `x.....x.x.....x.` 18 %, `x...x.x.....x.x.` 12 %, `x.....x.x...x...` 8–25 %, le un joué, pas d'anticipation (G2G, archives) | `x...x...x...x...`, `x...x...x.x.x...`, `x.x...x.x.x...x.`… (G2G : 11 %, 10 %, 8 %) ; vélocité 65 | güiro `x...x.x.x...x.x.` 79 %, cloche en noires, maracas `..xx..xx..xx..xx`, conga 4, 12, 14 ; kit : charleston et ride en croches, cross-stick sur les noires | motifs et kit mesurés (G2G, archives) ; sans clave (0 détection sur 78 pièces) |
| `bolero` | `x.....x.x...x...` **38 %** (pas 0, 6, 8, 12 : le « et » de 2 est joué, ce n'est pas « 1 et 3 »), `x.....x.x.....x.` 17 % | arpégé : croches `x.x.x.x.x.x.x.x.` (15 %), vélocité 56 ; accords « descendants » sur les temps, « montants » sur les croches (`spread`) | bongo martillo `x.x...x.x.......`, maracas `..x.x..xx...x..x`, cloche clairsemée, ride 3,2 coups par mesure ; **balais** permis (kit 40) | motifs et kit mesurés ; balais, écart d'arpège (16 et 12 ms) et intensité basse : métier (aucun MIDI ne distingue les balais) |
| `mambo` | `x.......x...x...` 15 %, `...x..x....x..x.` 10 % (tumbao syncopé, anticipé), `x.....x.x...x...` 10 %, `x..x..x.x..x..x.` (archives) | `x...x...x.x.x.x.` 8 %, `..x...x.x...x...` 5 %, `.xxx.x.x.xxx.x.x` 4 % ; hors temps 0,68 ; vélocité 61 | conga en croches, güiro `x..xx..xx..xx..x` 84 %, cloche variable (noires : 11 % seulement), timbale 10 et 14, bongo `x.x.....x.x.....` ; crash | motifs mesurés ; **cuivres au sommet** (`mambo_cuivres`) et énergie haute : métier ; la batterie de mambo n'est mesurée par aucune source (G2G : kit presque vide) |
| `songo` | `......x...x.x.x.` 19 %, `x.....x...x.x.x.` 13 %, le un rare (0,28), anticipation 78 % | `..x.x.x...x...x.` 12 %, `..x...x...x...x.` 8 % ; hors temps 0,7 | **batterie GMD `latin/brazilian-songo` mesurée** (449 mesures, 2 batteurs) : grosse caisse pas 3, 6, 11, 14 (≈ 1,0), caisse claire en cascara (pas 3, 5, 7, 9, 11, 13), pédale sur les noires ; conga croches, cloche `x.......x.......`, güiro, timbale `......x...x.x.x.` | batterie GMD (« juste ») et basse G2G ; la caisse claire est en cascara sans balais |

Le kit des sous-styles autres que `songo` vient de Groove2Groove (Band-in-a-Box, CC BY-NC 4.0), de LMD et des archives MIDI :
**séquencés, quantifiés, vélocités de sources saturées**. Seules les probabilités par pas (médiane des sources directes admises
par le labo, moyenne pondérée pour `songo` : GMD 2, G2G 1) servent, à des seuils par densité qui sont des réglages de service ;
les vélocités restent celles du kit de 019. Statut juridique : agrégats seulement (principe VII), à confirmer par le
propriétaire pour les sources NC.

**Mesures du labo** (`make styles-distance`, 16 graines × 48 mesures, voir `specs/021-sous-styles/p1-afrocubain.md`) : chaque
sous-style est plus proche de sa référence que de celle du `son`, sauf `mambo` (mêmes données restreintes à Groove2Groove : oui) ;
le profil sans imposition passe de 1,53 à 1,40 de `afrocuban.json` (labo `8853b14`).

## Percussions latines du `son` et du `songo` (phase 021, P2, `TUNING_VERSION` 38)

Compte rendu, mesures avant / après (juge L4, distance L3) et limites : `specs/021-sous-styles/p2-percussions-latines.md`. Écrit par `specs/021-sous-styles/p1/construire.py`
(`SON`, `LATIN["songo"]`, `VELOCITY_G2G`, `LEVEL_SCALE`, `KIT_DELTA`) ; **ce qui précède sur le tumbao de conga, la cloche de ride et le shaker du `son` est remplacé par ce qui suit**.

- **`son`** : conga aux pas 4, 12 (sourde) et 14 (ouverte) (G2G `....x.......x.x.` 42 % ; IEMP .84, .86, .78), plus 2 et 10 (ouverte, probabilité 0,75 : IEMP .61 à .88) au corps ; cloche = **cowbell** (touche 56) sur les temps 1 et 3 dès l'exposition
  (G2G 88 %, IEMP .72 à .89), la cloche de ride (53) de 019 est retirée ; güiro `x...x.x.x...x.x.` (G2G 96 %) et bongo martillo `x.x...x.x.x.....` (33 %) au corps ; au sommet : cowbell sur les quatre temps et le pas accentué par la clave (métier), bongo, maracas, timbales (métier) ; shaker retiré (aucune source).
- **`songo`** : conga 2, 4, 8, 10, 12, 14 (G2G : probabilités par pas ≥ 0,5), cloche 0 et 8 (mesure B : + 6 et 14, 33 %), güiro `x..xx..xx..xx..x`, shaker `x.x.x.x.x.x.x.x.` (90 %) au corps ; bongo `x.x...x.........` et maracas `x.x.xx.x........` au sommet.
- **Niveau** : vélocités moyennes de G2G par famille, ramenées au budget du mixage natif (`LEVEL_SCALE`), couche latine à −4 dB du mix dans le rendu du juge (avant −9,3 et −13,5 dB) ; kit baissé dessous (`son` −18, `songo` −8). Réglages de mixage, non mesures de corpus.
- Contrat : `harmonium_core/tests/gmd_afrocuban_sous_styles_tests.rs` (figures et vélocité des congas), `gmd_afrocuban_profile_tests.rs` (cloche).

## Mambo (phase 021, P3, `TUNING_VERSION` 39)

Compte rendu, mesures avant / après et limites : `specs/021-sous-styles/p3-mambo.md`. Écrit par `specs/021-sous-styles/p1/construire.py`
(`LATIN["mambo"]`, `BASS["mambo"]`, `BASS_ACCENT`, `COMPING["mambo"]`) ; **ce qui précède sur le mambo est remplacé par ce qui suit**.

- **Référence corrigée** (labo, branche `wquintal/021-p3-mambo`) : les titres de variété qui portent « mambo » sans en être un (Lou Bega, Shaft, Paparizou…) sont exclus ;
  le tempo des styles Band-in-a-Box à clave d'une mesure est compté en noires du moteur (×2) ; les accords de Groove2Groove viennent de la grille ABC (plus d'inférence).
- **Kit** : probabilités par pas de G2G et des archives (LMD, entièrement de variété, n'y est plus). **Niveau inchangé** : la couche latine reste à −10 dB du mix (G2G −3,7 dB) parce que la remonter à la vélocité de G2G fait tomber P(Latin---Mambo) du juge (0,22 % → 0,09 %) : à trancher à l'écoute.
- **Basse** : fondamentale à l'octave grave sur trois gabarits (étendue 10 → 17 demi-tons, G2G 17) ; accents de vélocité (écart type 7 → 12, G2G 15).
- **Comping** : motifs plus denses (G2G : 7,8 attaques par mesure contre 4,6). **Percussion** : maracas en croches et timbale (pas 10 et 14, probabilités mesurées) dès le niveau `medium`.
- Les autres sous-styles et les autres profils gardent leurs notes (MIDI identiques, 16 graines).

## Kit remesuré : grosse caisse GM 35 (phase 021, R2, `TUNING_VERSION` 46)

Compte rendu et tableaux : `specs/021-sous-styles/r2-reprises-batterie.md`. Le labo ne lisait pas la grosse caisse General MIDI 35 ni le tom 41 (Groove2Groove, Lakh et les archives
les jouent partout) : les probabilités par pas du kit de `cha_cha`, `bolero`, `mambo` et `songo` ont été remesurées et `p1/construire.py` a réécrit leurs patterns de batterie
(la percussion latine de P2 et les grilles de H2 ne bougent pas). Aux densités 1 et 2 la grosse caisse n'est plus tirée pas par pas : des pas indépendants à 0,2–0,5 jouent des
mesures que la banque ne contient pas (couverture des motifs de grosse caisse du mambo 0,74 → 0,46, répétition du couple grosse caisse / caisse claire 2,6 → 3,4, la distance de batterie du mambo passait de 1,96 à 2,16 contre
une référence pourtant plus fournie en grosse caisse). Elle est jouée en **motifs de mesure de la banque** (`kick_patterns` des sources du kit, motif vide compris ; trois motifs au plus, part ≥ 5 %, un pattern par motif,
tirés au poids mesuré) : `cha_cha` vide 48 %, `x.....x.x.....x.` 32 %, `x.....x.x.......` 20 % ; `bolero` `x.....x.x.......` 55 %, vide 32 %, `x.....x.x...x...` 12 % ; `mambo` vide 47 %, quatre temps 39 %, `......x.....x...` 14 % ;
`songo` `...x..x....x..x.` 43 %, `x..x..x.x..x..x.` 37 %, `x.....x.x.....x.` 20 %. La densité 0 garde les seuils par pas. Le moteur refuse plus de 256 phrases de percussion (`MAX_PHRASES`) : le `son` en garde 72 ; les quatre sous-styles
n'ont plus que deux formes de phrase (A puis B, en fin de partie ou non) au lieu de quatre. Le `son` garde son kit tel quel (`KIT_DELTA["son"] = -18`) :
l'argument de P2 (« le `son` de G2G n'a presque pas de kit ») tient pour Groove2Groove (0,57 coup par mesure, inchangé : 65 % de mesures vides) mais pas pour les autres
sources du `son` (LMD salsa 2,74, LMD clean 3,56, archives 1,21 par mesure) : **à réécouter avant de garder −18**.

## Mixage mesuré

Réglé sur le LUFS intégré en solo de chaque piste (graines 1 et 2, 48 mesures, arc du profil), pas à l'oreille :
`gmd_afrocuban_mix.py`. Cibles de service (celles de B8) : accords −26, basse −25, batterie −25,5, mix ≈ −21 à −22.

| Piste | LUFS en solo (graines 1 et 2) | Cible |
|---|---|---|
| Accords | −26,1 | −26 |
| Basse | −25,4 | −25 |
| Grosse caisse et congas graves (`PercussionLow`) | −29,4 | |
| Reste du kit (`PercussionHigh`) | −27,8 | |
| Batterie (somme en puissance) | −25,5 | −25,5 |
| Mix | −21,3 LUFS | −21 à −22 |

Crête vraie du mix : −4,3 dBFS (≤ −1). Les deux pistes de percussion partagent le canal 9 du kit GM : le niveau de
`PercussionHigh` s'applique aux deux (celui de `PercussionLow` est écrit égal et reste sans effet) ; l'équilibre se règle par
la vélocité de chaque voix.

## Contrat et preuves

`harmonium_core/tests/gmd_afrocuban_profile_tests.rs` (flux de `MeasureSnapshot`, graines 1 à 16 ou 1, 2, 3, 17) : le profil
distribué est celui du dossier ; grille par défaut = une des cinq boucles écrites, reprise identique à chaque chorus (≥ 4
tirées sur 16 graines) ; **clave respectée mesure par mesure** (0, 6, 12 | 4, 8, alternance continue sur cinq chorus, 3-2 et
2-3 vus sur 16 graines) ; **comping et batterie du même côté que la clave** ; tempo dans 105..128 et celui de la variante
(105, 110 ou 128) ; basse sur la basse publiée à chaque changement, dans 35..46 ; tumbao (pas 6 et 12, anticipation au pas 14,
notes de passage à un ou deux demi-tons de la cible) ; comping dans l'accord publié (celui de la mesure suivante pour une
attaque anticipée) et dans la tessiture de la variante ; batterie dans le kit, voix latines sur leurs pistes, cloche de ride
au corps et cowbell au sommet ; relances de fin de chorus sans toucher la clave ; feel droit ; arc (exposition et retombée plus
légères que le sommet, stop-time) ; mêmes graine, même sortie, 16 comping, 16 batteries, 16 basses distincts sur 16 graines ;
≥ 8 habillages distincts ; arc « orchestre ». Mutations vérifiées, variété, distance au GMD, basse, habillages :
`specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban.md`. Depuis P1, ce contrat est celui de `sous_style = son` (chaque
flux l'impose) ; tempo 105–128 puis 129–170 (deux modes), onze groupes tirés.

`harmonium_core/tests/gmd_afrocuban_sous_styles_tests.rs` (phase 021) : groupes exposés et noms des variantes ; chaque sous-style
imposé sur 16 graines publie `session` et reste dans son tempo, ses kits, ses énergies et ses arcs ; **bolero imposé : tempo 80–110,
jamais de kit power** ; sans imposition, `son` domine et les cinq sortent (64 graines) ; **clave imposée** (`trois_deux`,
`deux_trois`) : claves et montunos du `son` du bon côté sur cinq chorus, 16 graines ; seul le `son` joue les claves, `au_hasard` tire
les deux sens ; figures de percussion et gabarits de basse de chaque sous-style ; rejeu identique.

## Limites

- **Un idiome de batteur, pas un style.** Le kit vient de deux fichiers à un batteur chacun (« trop peu ») : composites de
  probabilités par pas, vélocités de pads TD-11 transposées au niveau de service du kit GM. Le style entier (3 fichiers, 276
  mesures, 2 batteurs) est « juste » ; sa moitié ternaire n'est pas représentée.
- **Section rythmique latine non mesurée.** Clave, montuno, tumbao, congas, cloche, bongos, timbales, shaker, maracas, güiro :
  règles de métier. Aucune écoute (D5) : le propriétaire écoute dans le studio ; un rythme écrit de mémoire peut être faux.
- **Tumbao avec le un joué.** Le tumbao strict tait le un (la basse joue sur le « et » du 2 et du 4, puis l'anticipation) ; les
  gabarits jouent aussi le pas 0 pour que la basse arrive sur la basse publiée à chaque changement, y compris sous stop-time.
- **Basse.** WJazzD LATIN ne mesure ni croche ni silence : l'arrivée sur la basse de l'accord est de 100 % ici (57 % [46–68] dans
  l'annotation WJazzD, qui n'est pas une marche idéale). La fenêtre de douze demi-tons donne p1 36, p50 41, p99 46 contre 31, 40,
  50 : l'étendue mesurée (dix-neuf demi-tons) n'est pas atteignable sans octave. Le moteur applique la note de passage à toute
  cible de basse différente (`next_target_differs`), pas seulement à un changement à la barre. Le plan de gabarits est fixé par air
  (49 % des mesures de basse changent d'un chorus au suivant, par les notes de passage seulement).
- **Rythme harmonique.** Toutes les grilles changent à la barre (100 % des mesures à un accord contre 87 % mesurés, changement au
  temps 3 : 0 % contre 15 %) : deux des quatre gabarits (1 et 2) font sonner leur quinte du pas 6 sur quatre pas, par-dessus le pas 8 : un changement
  au temps 3 ne serait pas suivi d'une attaque de basse.
- **Relances.** Le GMD n'a pas de relance afro-cubaine entière (fills isolés d'un batteur) ; seule la queue (pas 13 à 15) en est
  jouée, pour ne pas toucher la clave ; `fills_none_weight` (18) est un réglage.
- **Variante de clave rumba** (troisième coup au pas 11) : non tirable, voir « Manques du schéma ».
- **Mixage** : réglé au LUFS en solo, aucune écoute.
- **Sous-styles (P1) : aucune écoute.** Le propriétaire écoute dans le studio avant de déclarer le pilote fini ; un rythme écrit de
  mémoire de métier (cloche, balais, cuivres) peut être faux. Le mixage de 019 vaut pour les cinq sous-styles, il n'a pas été
  réglé par sous-style.
- **Le `mambo` (avant P3) ne passait pas le critère moyen du labo** (1,73 à sa référence contre 1,54 à celle du `son`) : sa référence mêle
  trois sources (G2G, LMD, archives MIDI) dont deux séquencées et saturées, que le profil ne peut approcher sans copier leurs
  vélocités ; sur Groove2Groove seul (la source commune à tous les sous-styles) il passe (1,45 contre 1,54).
- **Arpège du bolero** : un coup de comping ne joue qu'un accord ; l'arpège est un étalement de quelques dizaines de ms des notes
  de l'accord (`spread`), pas une ligne de notes séparées.
- **Clave** : seul le `son` la joue ; imposer une clave à un autre sous-style ne change rien (aucune phrase de ces sous-styles ne
  porte de côté de clave).

## Manques du schéma et du moteur (rien n'est contourné)

- **`[[fills]]` n'a pas de côté de clave** : une relance prend la main à `start_step` sans savoir si la mesure est « trois » ou
  « deux », donc ne peut pas commencer avant le pas 13 sans risquer le coup du pas 12. Un champ `clave` sur les relances
  autoriserait des relances de mesure entière.
- **Pas de tirage de variante de clave par graine** : les étiquettes de l'arc, qui nomment les patterns de chaque chorus,
  l'emportent sur celles d'une variante de session ; une clave rumba (autre pattern de `claves`) ne peut donc pas être tirée
  par la graine sans conflit de tags. Un tag de session qui compose avec ceux de l'arc, ou un champ `clave` pattern, le
  permettrait.
- **Le mode tiré n'est pas lié à la grille** : une boucle écrite ne sait pas si la tonalité de session est majeure ou mineure.
- **Gabarits de basse et changement au temps 3** : un gabarit ne peut pas dire « attaque au pas du changement si le changement
  tombe dans la mesure » ; il faut un gabarit à attaque au pas 8 (`motifs` + `reference = "chord_root"` le font par motif).
- **Stop-time** : `keep_steps` garde les attaques des pas listés de la mesure, pas l'anticipation de la mesure précédente (pas 14).
- **`PercussionLow` sans niveau propre** (canal 9 partagé) : le niveau d'une voix se règle par sa vélocité.

## Reproduire

```sh
# fichiers du profil (sauf README), labo en lecture seule
python3 specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban_generer.py --out profiles/gmd_afrocuban \
    --mix specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban_mix.json
# mixage
python3 specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban_mix.py --out specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban_mix.json
# preuves (depuis ~/Project/bascanada/harmonium, binaire du worktree) : voir specs/019-bibliotheque-accompagnements/b3/gmd_afrocuban.md
cargo test -p harmonium_core --test gmd_afrocuban_profile_tests
```

<!-- q0:début -->
## Corrections Q0 (phase 020, `TUNING_VERSION` 34)

Compte rendu, mesures avant / après et limites : `specs/020-qualite-des-styles/q0-corrections-rapides.md`. Scripts : `specs/020-qualite-des-styles/q0/` (`appliquer.py` : accents et mise en place, `batterie.py` : groove de batterie).

- **Accents du comping** (règle de métier : clave : pas 6, 14 et anticipation accentués, temps plats, doubles croches fantômes). Chaque coup garde la vélocité de 019 et reçoit un écart selon sa place, forme `afrocubain_comp`, amplitude 28, décalage de niveau -8 (le niveau moyen est conservé : la calibration du mixage reste valable) ; appuyés : croche de contretemps (+0,5), attaque anticipée (+0,9), pas 6 (+0,9), pas 14 (+1), pas 2 (+0,3) ; légers : 1re double croche (-0,6), 3e double croche (-0,4) ; coups probabilistes : -0,7 de plus. Plage de vélocité des accords et de la basse : 32 à 118 (`velocity_min`, `velocity_max` d'A6).
- **Accents de la basse** (tumbao : anticipation et pas 6 et 12 accentués) : forme `afrocubain_bass`, amplitude 14, décalage -6 ; appuyés : croche de contretemps (+0,4), attaque anticipée (+1), pas 6 (+0,7), pas 12 (+0,7) ; légers : contretemps 2 et 4 (-0,3), 1re double croche (-0,6), 3e double croche (-0,6) ; coups probabilistes : -0,8 de plus.
- **Groove de batterie** : phrases et patterns de 019 inchangés ; probabilité des coups secondaires 0,5, 5 note(s) fantôme(s) à 0,1, exposant des probabilités 0,5, phrases tenues ×16, part de fins de phrase sans relance ×0,25.
- **Mise en place** : basse sur les décalages de la grosse caisse (A6, par pas), accords sur la moyenne caisse claire / timekeeper ; `jitter` basse 0,02 et accords 0,02 pas (celui de la batterie est déjà mesuré) ; égrenage ancré sur la première corde quand le profil en a un (`anchor = 0`).

<!-- q0:fin -->
