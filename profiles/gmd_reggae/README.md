# `gmd_reggae` — accompagnement reggae sous une grille

Profil d'accompagnement **sous une grille d'accords** : basse au doigt, guitare claire en skank (attaques vers le haut, trois cordes aiguës) et batterie reggae du GMD. Sans grille fournie : deux parties de huit mesures à deux ou quatre accords. Aucune mélodie.

**Nom (principe VII).** Le profil nomme la source qui définit son style : le style `reggae` du Groove MIDI Dataset v1.0.0 (3 fichiers `beat`, 253 mesures, « juste » au sens de L2 ; le groupe 4/4 droit retenu n'en compte que 2, 132 mesures, deux batteurs, 16 fichiers `fill`). `reggae/slow` (1 fichier, 29 mesures, « trop peu ») et l'unique fichier ternaire ne sont pas lus. Ce n'est pas « le reggae » :
il décrit la batterie de DEUX fichiers joués par deux batteurs : les grooves y ont la grosse caisse sur les quatre temps (la moitié des mesures) plutôt que le « one drop » classique ; la basse et la guitare, elles, suivent le métier (temps 1 laissé vide, skank sur les contretemps).

## Mentions de licence

- **Groove MIDI Dataset v1.0.0** (Google LLC) — CC BY 4.0, <https://creativecommons.org/licenses/by/4.0/> : J. Gillick,
  A. Roberts, J. Engel, D. Eck, D. Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019.
  Les patterns, phrases et relances sont construits sur des probabilités par pas agrégées ; aucune mesure
  d'enregistrement. SHA256 de l'archive (vérifié par le labo avant toute lecture) :
  `651cbc524ffb891be1a3e46d89dc82a1cecb09a57c748c7b45b844c4841dcc1e`.
- Aucune autre source ; aucune source NC ni SA n'entre dans ce profil. Pas d'ODbL : WJazzD n'est pas lu.

Provenance chiffrée : `harmonium_lab/references/l2-ingestion.md` (§ 4.2), `references/gmd-*/`, `corpus/gmd/manifest.jsonl`.

## Grilles par défaut : provenance et droits

Quand l'utilisateur ne fournit pas de grille, le profil joue la partie A puis la partie B (8 mesures chacune ; une
boucle par partie est tirée par air selon la graine et les poids, puis tenue : un chorus fait 16 mesures). Les
grilles sont des **progressions d'accords de forme commune**, écrites relativement à la tonique (**la ionien** par défaut ; la variante
de session en tire une autre, voir « Habillage par graine »), pas copiées d'une partition ni d'une œuvre. Le Compendium du US Copyright Office (§802.5(A), éd. du
2021-01-28) range les « chord symbols based on standard chord progressions » parmi le matériau non protégeable
(*common property*) ; aucune œuvre n'est reproduite, aucune n'est nommée.

| Partie | Poids | Progression (mesure par mesure) |
|---|---|---|
| A (8 mesures) | 3 | I I IV IV (deux fois) |
| A (8 mesures) | 3 | I IV I V (deux fois) |
| A (8 mesures) | 2 | I vi IV V (deux fois) |
| A (8 mesures) | 1 | vi vi IV IV vi vi iii iii |
| B (8 mesures) | 3 | IV IV I I IV IV V V |
| B (8 mesures) | 2 | I V vi IV (deux fois) |
| B (8 mesures) | 2 | IV I IV I IV V I I |



## Écriture

4/4, 16 pas par mesure, une pulsation de 4 pas, feel droit (rapport de swing 0,5 : le GMD mesure 0,49 (médiane de 2 fichiers droits)). Tempo
102 noires/min par défaut, plage 83 à 121 : tempo des 2 fichiers `beat` du GMD (BPM du nom de fichier) : centile 10 = 83, médiane = 102, centile 90 = 121. Un chorus = 16 mesures ; 4 chorus par air
(un air par set) : le nombre de chorus est connu, la retombée de l'arc joue au dernier.

| Couche | Réglage |
|---|---|
| Basse | basse au doigt (programme 33), cinq motifs d'une ou deux mesures (« one drop » qui laisse le temps 1 vide, fondamentale longue, noires, contretemps, deux mesures) ; fenêtre 28..39 |
| Accords | guitare claire (programme 27), triades jouées vers le haut sur les trois cordes aiguës (`up_note_count = 3`, écart 4 ms) : huit rythmes d'une mesure étiquetés `sparse`, `medium`, `dense` (skank sur les contretemps, doublé en doubles croches), douze phrases de 2 à 4 mesures dont quatre `part_end` |
| Batterie | kit GeneralUser GS banque 128, programme 0 (kit standard) ; 8 patterns, 8 phrases distinctes, 1 relances ; densité 0 timekeeper, 1 ossature, 2 notes fantômes |
| Arc | exposition, corps, sommet, retombée : `arc.toml` (valeurs de service) |
| Timing | basse sur la grosse caisse, accords sur la caisse claire et le charleston (décalages par voix, Q0), jitter 0,02 pas ; batterie 0,06 pas |
| Mixage | master 20.0 dB, accords -14.1 dB, basse -13.9 dB, batterie -14.1 dB : réglages de service calés hors ligne (section Mixage) |

Odin n'est pas utilisé : aucune zone `[[odin.<Piste>.zones]]`, les timbres sont ceux de GeneralUser GS (D1).

## Mesures → paramètres

| Paramètre | Valeur | Mesure | Source |
|---|---|---|---|
| `meter.default_bpm` / `min_bpm` / `max_bpm` | 102 / 83 / 121 | tempo des 2 fichiers `beat` (4/4 droit) : médiane et centiles 10 et 90 ; BPM du nom de fichier | GMD |
| `meter.default_swing_ratio` | 0,5 | rapport médian des fichiers retenus 0,49 (médiane de 2 fichiers droits) | GMD |
| Patterns de batterie | 8 | groupes ci-dessous, seuils d'éligibilité du profil, seuils de probabilité de L2 | GMD |
| Phrases de batterie | 9 entrées (3 densités) | mesurées : suites de groupes vues ≥ 3 fois (≥ 2 si la suite change de groupe) dans ≥ 2 fichiers ; 6 phrases de groove tenu 4 mesures ajoutées pour les groupes sans suite mesurée (règle de métier) | GMD |
| Relances | 1 groupes × 1 étiquettes × 2 densités | fichiers `fill` (16) | GMD |
| Basse, comping, grilles | — | **aucune mesure** : règles de métier (one drop, skank sur les contretemps) | règles |
| Plages de tempo de la session, swing léger | voir « Habillage par graine » | centiles des BPM du GMD ; rapport médian des fichiers `swing` | GMD |
| Micro-timing par voix, coups probabilistes | voir « Habillage par graine » et `percussion.toml` | médianes en ms par rôle ; probabilité par pas du groupe | GMD |
| Tonalités, instruments, kits, voicings, registre, énergie, arcs nommés, mixage, vélocités | — | réglages de service (règles de métier) | — |

### Batterie : groupes retenus

Fichiers `beat` : 2, mesures 132, batteurs 2. Seuils d'éligibilité de ce profil :
au moins 2 fichiers, 6 mesures, aucun fichier au-delà de 90 % du groupe (deux fichiers 4/4 droits et deux batteurs seulement : seuils réduits à deux fichiers et six mesures (les seuils de L2 ne retiennent aucun groupe)).

| Groupe (timekeeper:figure ou pas exacts) | Étiquette | Mesures | Fichiers | Batteurs |
|---|---|---|---|---|
| `hat_closed:quarters_plus` | hat | 19 | 2 | 2 |
| `hat_closed:eighths` | hat | 16 | 2 | 2 |
| `hat_closed:pas:0,2,4,6,8,10,12` | hat | 6 | 2 | 2 |


Relances retenues :

| Longueur | Pas de départ | Fichiers | Batteurs | Seuil de probabilité |
|---|---|---|---|---|
| 1 mesure(s) | 0 | 15 | 1 | 0.25 |

## Mixage

Aucune mesure de corpus ne donne un mixage : les niveaux de piste sont calés hors ligne, en silence
(`calibrer_mix.py` : rendus WAV de 48 mesures, graines 1 et 2, LUFS intégré en solo par piste) sur les mêmes cibles
pour tous les profils `gmd_*` : accords −26 LUFS, basse −25, batterie (grosse caisse + reste du kit) −25,5, soit un mix
d'environ −21,5 LUFS (`wjazzd_swing` : −22,2).

| Piste en solo | LUFS intégré |
|---|---:|
| accords | -26.1 |
| basse | -25.1 |
| grosse caisse | -28.3 |
| reste du kit | -30.3 |
| batterie (somme en puissance) | -26.2 |
| mix complet | -22.0 |


## Habillage par graine (`session.toml`, A2 ; R2-styles)

Une graine tire **un habillage** : un tirage indépendant par groupe, tous les groupes se combinent (9 groupes,
29 variantes, **25920 habillages possibles**). Le tirage est stable par graine, rejoué après un seek, et **l'hôte gagne** : `SetBpm` impose le tempo, `SetSwing`
le swing, `[fixed_tonality]` du profil de l'hôte (la grille de training, transposée par lui) la tonalité (la variante est
alors ignorée) ; programmes, voicings, registre, énergie et arc n'ont pas de commande (un hôte qui n'en veut pas installe
un profil sans `[session]`). Ce profil n'a donc **plus de `[fixed_tonality]`** : la tonalité par défaut (la ionien) n'est
que la plus pondérée.

| Groupe | Variantes (poids) | Ce que règle le groupe | D'où vient la valeur |
|---|---|---|---|
| `tempo` | lent (1), medium (1), vif (1) | tempo (plage de BPM, un entier tiré) | GMD : centiles des BPM des fichiers `beat` |
| `tonalite` | la_ionian (3), sol_ionian (2), re_ionian (2), do_ionian (1), mi_ionian (1) | tonique et mode du premier air (grille relative transposée) | métier : tonalités courantes du style |
| `comping` | guitare_claire (3), guitare_sourdine (2), orgue (2), piano (1) | programme des accords | métier |
| `basse` | doigts (4), fretless (2), mediator (1) | programme de la basse | métier |
| `kit` | standard (4), room (2), electronique (1) | kit de la banque 128 | métier ; le GMD est joué sur un kit électronique Roland TD-11 |
| `voicing` | triades_serrees (4), ouvert (1) | famille de voicings du comping | métier |
| `registre` | normal (4), haut (1) | octave du comping | métier |
| `energie` | doux (1), normal (2), fort (1) | multiplicateurs d'intensité et de densité de base | service |
| `arc` | defaut (3), orchestre (2), direct (1), montee (1) | arc : `[arc]` du profil ou arc nommé de `session.toml` | service (aucun corpus ne donne l'arc d'un morceau) |

Les arcs nommés (`orchestre` : le comping et le kit changent de chorus en chorus et reviennent aux programmes de la session ;
`direct` : pas d'exposition ; `montee` : un cran par chorus) sont écrits dans `session.toml`, mêmes valeurs de service que
`arc.toml`. Tous les instruments sont des programmes General MIDI de GeneralUser GS (banque 0) et des kits de la banque 128
(0, 8, 16, 24, 25), vérifiés dans la banque ; aucune zone Odin (D1).

**Micro-timing par voix** (`performance.tracks.Percussion*.voices`, A6) : médianes de l'écart à la grille mesurées dans le
GMD (groupe 4/4 droit de `reggae`, pondérées par l'effectif), en **fraction de pas au tempo par
défaut (102 BPM)** : un pas = 15 000 / BPM ms ; les décalages mesurés en ms ne suivent donc pas exactement le tempo tiré
(à 130 BPM le même retard en ms vaut 24 % de pas de plus). `jitter` : amplitude d'un tirage uniforme dont l'écart-type est celui
mesuré, plafonnée à 0,1 pas (borne du schéma ; l'écart-type mesuré est de 0,11 à 0,20 pas).

| Voix | Note GM | Sur le temps (pas) | Hors temps (pas) | Jitter (pas) |
|---|---:|---:|---:|---:|
| kick | 36 | -0.101 | -0.101 | 0.10 |
| sidestick | 37 | -0.135 | -0.169 | 0.10 |
| snare | 38 | -0.120 | -0.142 | 0.10 |
| hat_closed | 42 | -0.121 | -0.142 | 0.10 |
| hat_pedal | 44 | -0.200 | -0.200 | 0.10 |
| hat_open | 46 | -0.162 | -0.115 | 0.10 |

**Coups probabilistes** (`probability`, A6) : 56 coups de `percussion.toml` jouent avec la probabilité par pas mesurée dans le
groupe (grosse caisse, caisse claire, cross-stick entre 0,08 et le seuil de la densité ; notes fantômes à la densité 2),
au lieu d'un coup certain dès 0,25 (0,3 pour funk et New Orleans) ou absent : le tirage est sans état (graine, mesure, pas, note) donc stable par graine.

**Voicings** : `chords.color` (tension 9, 11 ou 13 que la qualité permet, jamais en conflit avec la grille, D4) et
`chords.register_drift` (dérive bornée du centre) sont déclarés ; ils n'agissent que sur les familles de voicings qui les
lisent (pas `close_triad`).


## Variété entre graines et entre chorus (D6)

Entre graines : une des quatre boucles de la partie A et trois de la partie B, le plan de motifs de basse, les rythmes et phrases de comping, les groupes de batterie (groupes de charleston fermée) et leurs phrases, les relances. Entre chorus : l'arc (comping clairsemé puis dense, breaks, stop-time) ; la batterie n'a qu'un timekeeper (`hat`).

Mesuré par `harmonium-lab seed-variety --chorus 4` (16 graines × 4 chorus, `resumer_variete.py`) :

| Couche | Mesures changées d'un chorus au suivant | Paires de chorus identiques | Chorus distincts / graine | Suites distinctes (16 graines) | Distance graduée entre graines |
|---|---:|---:|---:|---:|---:|
| accompagnement | 98% | 0% | 4.0 | 16 / 16 | 57% |
| accords | 0% | 100% | 1.0 | 8 / 16 | 51% |
| basse | 2% | 46% | 2.0 | 16 / 16 | 89% |
| batterie | 91% | 0% | 4.0 | 16 / 16 | 28% |
| comping : rythme | 84% | 0% | 4.0 | 16 / 16 | 23% |
| comping : voicings | 89% | 0% | 4.0 | 16 / 16 | 95% |




## Distance de la batterie au GMD

`distance_gmd.py` : fréquence d'attaque par pas de chaque voix (Bray-Curtis, 0 = identique), 16 graines × 47 mesures, contre TOUTES les mesures `beat` 4/4 droites du style. « Non calibrée » : le même profil avec la batterie de `wjazzd_swing` et sans arc.

| Voix | Profil | Profil sans arc | Copie non calibrée |
|---|---:|---:|---:|
| any | 0.151 | 0.149 | 0.319 |
| hat | 0.079 | 0.084 | 0.801 |
| kick | 0.161 | 0.160 | 1.000 |
| moyenne | 0.179 | 0.186 | 0.780 |
| ride | 1.000 | 1.000 | 1.000 |
| snare | 0.326 | 0.352 | 1.000 |

## Limites

- **Fiabilité** : « juste » pour le style (3 fichiers), mais **le groupe retenu ne compte que deux fichiers et deux batteurs** : la variété de batterie d'une graine à l'autre est faible par construction (trois groupes, donc trois patterns par densité au plus). Le profil ne dit rien du reggae joué par d'autres batteurs.
- **Pas d'orgue « bubble »** : un seul instrument d'accords par profil (la guitare tient le skank).
- **Pas de retard sur le temps** (le micro-timing reggae n'est pas mesuré ici ; décalage par piste de basse et d'accords à 0).
- **Basse et comping : règles de métier**, jugées à l'écoute seulement (D5 : aucune écoute exigée ; des preuves chiffrées,
  compte rendu `specs/019-bibliotheque-accompagnements/b8-profils-gmd.md`). WJazzD ne mesure que la basse du jazz ; aucun corpus distribuable de
  voicings ni de rythmes de comping (décision F3).
- **Batterie** : kit électronique Roland TD-11, dix batteurs en tout ; les vélocités et le micro-timing sont ceux du
  kit (niveaux recalés au kit de rendu). Un groupe de peu de fichiers décrit un batteur, pas un style (L2 § 4.1).
- **Manques du schéma** (comptes rendus B8 et R2-styles) : accords de puissance (« 5 »), options de basse d'A4
  (`walking.*` : notes fantômes, croches, notes répétées, arrivée) exclusives de `motifs` et de `templates` donc
  inutilisables avec des riffs, feel de basse et étiquettes d'arc pour les motifs de basse (`bass_feel` exige la marche),
  groupes de session indépendants (un kit « power » avec un tempo lent n'est pas exclu), boucle de grille fixe par air.

## Grille par chorus (A7, `harmony.tour_variants = 4`)

La grille tirée une fois par air et tenue à chaque chorus (0 % de mesures d'accord changées d'un chorus au suivant) est
remplacée par un tirage par chorus : le chorus `n` joue le tirage `n mod 4` (le premier est celui de l'air). Mesuré par
`harmonium-lab seed-variety --chorus 4` (16 graines × 4 chorus ; avant → après) : accords changés d'un chorus au suivant
0 % → 55 %, paires de chorus identiques 100 % → 7 %, suites d'accords distinctes sur 16 graines 8 / 16 → 16 / 16 ;
basse changée (elle suit la fondamentale des accords) 7 % → 57 %. Poids et progressions de métier, aucun corpus de grilles.

## Régénérer

`percussion.toml` est généré : `{venv du labo}/bin/python specs/019-bibliotheque-accompagnements/b8/generer.py gmd_reggae`
(lit le GMD en cache vérifié, n'écrit rien dans le labo). Les autres valeurs sont portées à la main dans `profile.toml`
(`styles.py` les génère aussi : le script réécrit tout, README compris).

<!-- q0:début -->
## Corrections Q0 (phase 020, `TUNING_VERSION` 34)

Compte rendu, mesures avant / après et limites : `specs/020-qualite-des-styles/q0-corrections-rapides.md`. Scripts : `specs/020-qualite-des-styles/q0/` (`appliquer.py` : accents et mise en place, `batterie.py` : groove de batterie).

- **Accents du comping** (règle de métier : skank : « et » des pas 6 et 14 très appuyés, temps 1 et 3 plus légers (one drop)). Chaque coup garde la vélocité de 019 et reçoit un écart selon sa place, forme `reggae_comp`, amplitude 22, décalage de niveau -15 (le niveau moyen est conservé : la calibration du mixage reste valable) ; appuyés : croche de contretemps (+1), attaque anticipée (+0,8), pas 6 (+1), pas 14 (+1) ; légers : temps 1 (-0,8), temps 3 (-0,5), contretemps 2 et 4 (-0,4), 1re double croche (-0,8), 3e double croche (-0,6) ; coups probabilistes : -0,8 de plus. Plage de vélocité des accords et de la basse : 32 à 118 (`velocity_min`, `velocity_max` d'A6).
- **Accents de la basse** (temps 3 appuyé (one drop), temps 1 moyen) : forme `reggae_bass`, amplitude 18, décalage -6 ; appuyés : temps 1 (+0,5), temps 3 (+1), attaque anticipée (+0,4) ; légers : 1re double croche (-0,6), 3e double croche (-0,6) ; coups probabilistes : -0,8 de plus.
- **Groove de batterie** : phrases et patterns de 019 inchangés ; probabilité des coups secondaires 1, 3 note(s) fantôme(s) à 0,05, exposant des probabilités 1, phrases tenues ×64, part de fins de phrase sans relance ×1.
- **Mise en place** : basse sur les décalages de la grosse caisse (A6, par pas), accords sur la moyenne caisse claire / timekeeper ; `jitter` basse 0,02 et accords 0,02 pas ; `jitter` de la batterie 0,06 pas (écart-type intra-fichier du GMD) ; égrenage ancré sur la première corde (`anchor = 0`).

<!-- q0:fin -->

## Corrections Q1 (phase 021, `TUNING_VERSION` 37)

Compte rendu, sources et mesures avant / après : `specs/021-sous-styles/q1-corrections.md`. Données seulement.

- **Vélocité de la charleston pédale et de la charleston ouverte** : dans les patterns de `percussion.toml`, `delta_velocity` du coup `pedal` (pas 0) 63 / 65 → 20 et du coup `open` (pas 14) 51 → 3 ; les voix gardent leur niveau (62 et 76) : les deltas de 019 faisaient jouer ces deux coups à 125 et 127 (saturés). Mesuré par le labo : pédale 121 → 80, ouverte 122 → 77 ; cibles : pédale Dubroom 108 / LMD 79 / RWC 84 (GMD 45, hors de la plage des trois autres) soit la médiane 82 ; ouverte GMD 64 / Dubroom 67 / LMD 91 / RWC 113 soit la médiane 79. Écart à la banque : pédale 3,1 → 1,5, ouverte 2,9 → 1,7.
- **Comping : coups sur les temps 2 et 4** : motifs 8 (médian), 9 (dense) et 10 (clairsemé) dans `comping` et trois phrases dans `profile.toml`, voir le commentaire de la table. Part d'attaques hors temps 0,98 → 0,88 (références 0,58 à 0,68), anticipations 0,29 → 0,27 (références 0,13 à 0,24), notes fantômes 0,19 → 0,14. Un poids deux fois plus fort donnait 0,85 et 0,27 : on s'arrête là pour garder le skank. Distance du comping 1,60 → 1,56 ; de la batterie 1,55 → 1,43.

<!-- q1:fin -->
