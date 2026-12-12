# `gmd_reggae` — accompagnement reggae sous une grille

Profil d'accompagnement **sous une grille d'accords** : basse au doigt, guitare claire en skank (attaques vers le haut, trois cordes aiguës) et batterie reggae, en **trois sous-styles** (phase 021, G4) : `one_drop`, `rockers`, `steppers`. Sans grille fournie : deux parties de huit mesures à deux ou quatre accords. Aucune mélodie.

**Nom (principe VII).** Le profil nomme la source qui définit son style à l'origine : le style `reggae` du Groove MIDI Dataset v1.0.0 (3 fichiers `beat`, 253 mesures, « juste » au sens de L2 ; le groupe 4/4 droit retenu n'en compte que 2, 132 mesures, deux batteurs, 16 fichiers `fill`). `reggae/slow` (1 fichier, 29 mesures, « trop peu ») et l'unique fichier ternaire ne sont pas lus. Depuis G4 la batterie, la basse et le comping viennent de la banque du labo (six sources, jamais sommées) ; le GMD n'est plus qu'une source de batterie parmi d'autres (`steppers` : ses deux fichiers ont la grosse caisse sur les quatre temps) et la source des relances. Le profil ne dit rien du reggae joué en 12/8 ou en triolets (D1 : autre nombre de pas).

## Mentions de licence

- **Groove MIDI Dataset v1.0.0** (Google LLC) — CC BY 4.0, <https://creativecommons.org/licenses/by/4.0/> : J. Gillick,
  A. Roberts, J. Engel, D. Eck, D. Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019.
  Les patterns, phrases et relances sont construits sur des probabilités par pas agrégées ; aucune mesure
  d'enregistrement. SHA256 de l'archive (vérifié par le labo avant toute lecture) :
  `651cbc524ffb891be1a3e46d89dc82a1cecb09a57c748c7b45b844c4841dcc1e`.
- **Sous-styles (021, G4)** : des **agrégats** (probabilités par pas de chaque rôle de batterie, motifs x/. d'une mesure de basse et de comping,
  tempos) de trois sources de la banque du labo entrent dans `percussion.toml`, `profile.toml` et `session.toml` ; aucune note ni mesure n'est copiée :
  Dubroom « Original Reggae MIDI Files » (CC BY-NC-SA 4.0, 106 séquences d'un collectif), Groove2Groove (Cífka, Şimşekli, Richard 2020, CC BY-NC 4.0 :
  styles Band-in-a-Box, statistiques seules), Lakh MIDI Dataset (CC BY 4.0, compilation, droits des œuvres non garantis). **Statut à confirmer par le
  propriétaire** (sources NC et SA dont seuls des agrégats entrent dans un profil MIT OR Apache-2.0 : même question que `gmd_country` et `gmd_afrocuban`).
  RWC (Pledge AIST) et MidiCaps (trop peu de pièces par sous-style) ne fournissent aucune valeur. Pas d'ODbL : WJazzD n'est pas lu.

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

4/4, 16 pas par mesure, une pulsation de 4 pas, feel droit (rapport de swing 0,5 : le GMD mesure 0,49 (médiane de 2 fichiers droits)). Tempo : une plage par sous-style (`session.toml`, groupe `tempo`), 106 à 140 noires/min pour le profil (défaut 124, milieu des plages) ; **avant G4 : 83 à 121 (défaut 102), les 2 fichiers du GMD**. Un chorus = 16 mesures ; 4 chorus par air
(un air par set) : le nombre de chorus est connu, la retombée de l'arc joue au dernier.

| Couche | Réglage |
|---|---|
| Basse | basse au doigt (programme 33) ; **gabarits par sous-style** (8 par sous-style : motifs x/. d'une mesure vus dans au moins trois pièces du sous-style, poids = part moyenne par source, fondamentale ou quinte selon le pas, durée mesurée) ; fenêtre 28..39 |
| Accords | guitare claire (programme 27), triades jouées vers le haut sur les trois cordes aiguës (`up_note_count = 3`, écart 4 ms) : **motifs par sous-style et par niveau** `sparse`, `medium`, `dense` (`one_drop_sparse`… ; ceux de `steppers` non préfixés), motifs mesurés (skank sur les contretemps, coups sur les temps 2 et 4, croches continues du clavier), 15 phrases par sous-style dont trois `part_end` |
| Batterie | kit GeneralUser GS banque 128, programme 0 (kit standard) ; **un pattern par source, sous-style et densité** (voir « Sous-styles ») ; densité 0 timekeeper, 1 ossature, 2 notes fantômes ; relances du GMD, communes |
| Arc | exposition, corps, sommet, retombée : un arc par sous-style (`arc.toml` pour `steppers`, `session.toml` pour les deux autres ; valeurs de service) |
| Timing | basse sur la grosse caisse, accords sur la caisse claire et le charleston (décalages par voix, Q0), jitter 0,02 pas ; batterie 0,06 pas |
| Mixage | master 20.0 dB, accords -14.1 dB, basse -13.9 dB, batterie -14.1 dB : réglages de service calés hors ligne (section Mixage) |

Odin n'est pas utilisé : aucune zone `[[odin.<Piste>.zones]]`, les timbres sont ceux de GeneralUser GS (D1).

## Sous-styles (phase 021, G4, `TUNING_VERSION` 45)

Groupe de session exposé `sous_style` (`[session] exposed`), défini par **l'endroit où tombe la grosse caisse** (les guides de batterie le disent ainsi :
<https://lumbeat.com/drum-machine/patterns/reggae/>) :

| Sous-style | Grosse caisse | Poids | Tempo (BPM, noires) |
|---|---|---:|---|
| `one_drop` | pas sur le temps 1 ; grosse caisse (et cross-stick) sur le 3 | 3 | 124–140 |
| `rockers` | sur les temps 1 et 3 | 3 | 110–135 |
| `steppers` | à chaque noire | 2 | 106–130 |

`roots` et `dancehall` **ne sont pas séparés** : aucune source symbolique ne les étiquette (le dembow est un motif de machine, absent des sources) et la
grosse caisse seule ne les distingue pas d'un one drop ou d'un rockers lents. Les groupes `tempo` et `arc` dépendent du sous-style par `when`
(chacun garde, pour tout sous-style, au moins une variante tirable) ; une variante imposée par l'hôte l'emporte même hors de sa condition.

**Références.** Aucune source n'étiquette le sous-style (Band-in-a-Box : « Reggae 3 », « Ska » ; Lakh, Dubroom : « reggae » ; RWC : trois morceaux) : le labo
(`harmonium_lab src/harmonium_lab/styles/reggae_build.py`, `make reggae-measures`) **classe chaque pièce par sa grosse caisse** (≥ 0,5 des mesures non vides sur le
temps : one drop < 0,5 sur 1, 2, 4 et ≥ 0,5 sur 3 ; rockers ≥ 0,5 sur 1 et 3, < 0,5 sur 2 et 4 ; steppers ≥ 0,5 sur trois temps dont le 3), puis mesure chaque classe par
source, sans jamais sommer les sources (`references/styles/reggae_<sous_style>.json`, `reggae-sous-styles.json`, `reggae-motifs.json`).

| Pièces classées (grille droite de 16 pas, batterie lue) | `one_drop` | `rockers` | `steppers` | autre | écartées (sans batterie, ternaire) |
|---|---:|---:|---:|---:|---:|
| Dubroom (106) | 10 | 35 | 32 | 21 | 8 |
| Groove2Groove (272) | 4 | 88 | 6 | 66 | 108 |
| Lakh MIDI Dataset (136) | 2 | 36 | 26 | 20 | 52 |
| MidiCaps (7) | 2 | 1 | 0 | 1 | 3 |
| RWC (3) | 1 | 2 | 0 | 0 | 0 |
| GMD (4 `beat`) | 0 | 0 | 2 | 1 | 1 |

Les seules sources de fiabilité « juste » ou plus par sous-style : `one_drop` Dubroom et Groove2Groove (**4 pièces, 2 styles Band-in-a-Box**) ; `rockers` Dubroom,
Groove2Groove, Lakh ; `steppers` Dubroom, Groove2Groove, Lakh (GMD : 2 fichiers, « peu », gardé parce que c'est le seul jeu humain). Les mesures de grosse
caisse de ces sources étaient fausses avant G4 : le labo ne lisait pas la grosse caisse GM 35 (`measure.drum_role`, corrigé), ce qui sous-comptait
les sources séquencées ; toutes les références ci-dessous sont celles du labo corrigé.

**Valeurs : mesuré ou règle de métier.**

| Paramètre | Valeur | Statut |
|---|---|---|
| Batterie : patterns | un pattern par source, sous-style et densité (27 patterns) : probabilité par pas de la grosse caisse, de la caisse claire, du cross-stick, de la charleston fermée et ouverte de la source ; coup sous 0,9 joué avec sa probabilité ; seuils par densité (0 : timekeeper, 1 : ossature, 2 : notes fantômes) | **mesuré** (probabilités) ; seuils et vélocités de voix : service |
| Batterie : phrases | un groove tenu 4 mesures (poids 4) ou 2 mesures (poids 1) d'**une seule** source ; la graine tire la source | métier (les sources se contredisent : `rockers` Dubroom met la caisse claire sur le 3, Groove2Groove et Lakh sur 2 et 4) |
| Batterie : relances | celles du GMD (16 fichiers `fill`), communes aux trois sous-styles | **mesuré** (GMD) |
| Basse | 8 gabarits par sous-style : motifs x/. vus dans ≥ 3 pièces, poids = part moyenne par source (une source n'en pèse pas plus qu'une autre) ; hauteur : fondamentale, quinte là où elle l'emporte au pas ; durée mesurée | **mesuré** ; vélocités (100 / 92 / 84) : service (celles des sources sont saturées) |
| Comping | 9 à 12 motifs par sous-style, rangés en `sparse` (≤ 3 attaques), `medium` (4 à 7), `dense` (≥ 8) ; direction : « up » sur les contretemps, « down » sur les temps ; vélocités : accents de Q0 | **mesuré** (motifs, durées) ; vélocités, directions : métier. `one_drop` n'a qu'une source de comping (Dubroom, claviers) et emprunte ses motifs `sparse` à `rockers` et `steppers` (commentaire de chaque motif) |
| Tempo | du centile 10 moyen au plus haut tempo médian des sources de batterie du sous-style | **mesuré** (le centile 90 est écarté : une séquence Dubroom compte parfois le one drop à la blanche) |
| Poids des sous-styles, arcs, tonalités, instruments, kits, voicings, registre, énergie, grilles, mixage | — | **règles de métier** |

Le profil ne joue **pas d'orgue « bubble » couplé au rythme** : l'instrument d'accords est un groupe d'habillage (`comping` : guitare claire, sourdine, orgue, piano) indépendant du
sous-style, et un champ de session ne se règle que par un groupe. Les croches continues du clavier de Dubroom (`x.x.x.x.x.x.x.x.`, `..x.x.x.x.x.x.x.`, voix « clavier » dans le
commentaire de chaque motif) sont dans les niveaux `medium` et `dense`, jouées par l'instrument tiré.

**Harmonie.** Pas de banque de boucles par sous-style : sur les grilles inférées de Dubroom, changements d'accord par mesure (médiane 1,03 / 1,03 / 0,94), part de mineur (0,27 / 0,27 / 0,16)
et accords distincts ne séparent pas les sous-styles (aucune autre source n'a de durées d'accord, Chordonomicon : événements sans durée). L'écart d'harmonie du reggae
(1,28, labo `references/styles/harmonie/README.md` : part de mineur 0,49 contre 0, accords de septième, répétition à 8 mesures) est celui du style entier, non d'un sous-style ; hors périmètre de G4.

**Mesure du labo** (`make style-check PROFILE=gmd_reggae ALL_EXPOSED=1`, **PASSE** ; L3 : 16 graines × 48 mesures, références du labo corrigé de la grosse caisse GM 35). Distance moyenne
à la banque (1,0 = l'écart typique entre deux styles) ; compte rendu et matrices : `specs/021-sous-styles/g4-reggae.md` :

| `reggae`, sans imposition, grille du profil | basse | comping | batterie | mise en place, tempo, swing | moyenne |
|---|---:|---:|---:|---:|---:|
| avant G4 (`TUNING_VERSION` 41) | 1,525 | 1,682 | 1,386 | 1,039 | 1,434 |
| après G4 (45) | 1,195 | 1,598 | 1,139 | 0,788 | 1,251 |

Chaque sous-style est plus proche de sa référence que des autres **en moyenne** (`one_drop` 1,13 contre 1,28 et 1,33 ; `rockers` 1,22 contre 1,24 et 1,39 ; `steppers` 1,19 contre 1,27 et 1,40) mais pas
couche par couche (comping, mise en place et tempo : les trois sous-styles se ressemblent dans les sources ; batterie du `rockers` : 1,28 contre 1,26 pour la référence du `one_drop`).
Q1 (comping) tenu : attaques hors temps 0,88 → 0,67 (références 0,65 à 0,67), anticipations 0,27 → 0,14 (0,13). Juge L4 : non concluant (le modèle ne reconnaît pas le reggae sous ce timbre).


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

Une graine tire **un habillage** : un tirage indépendant par groupe, tous les groupes se combinent (10 groupes,
40 variantes, **25920 habillages possibles** ; `tempo` et `arc` dépendent du sous-style par `when`). Le tirage est stable par graine, rejoué après un seek, et **l'hôte gagne** : `SetBpm` impose le tempo, `SetSwing`
le swing, `[fixed_tonality]` du profil de l'hôte (la grille de training, transposée par lui) la tonalité (la variante est
alors ignorée) ; programmes, voicings, registre, énergie et arc n'ont pas de commande (un hôte qui n'en veut pas installe
un profil sans `[session]`). Ce profil n'a donc **plus de `[fixed_tonality]`** : la tonalité par défaut (la ionien) n'est
que la plus pondérée.

| Groupe | Variantes (poids) | Ce que règle le groupe | D'où vient la valeur |
|---|---|---|---|
| `sous_style` (exposé) | one_drop (3), rockers (3), steppers (2) | étiquettes de basse, de comping et de batterie | grosse caisse des sources (labo) ; poids : métier |
| `tempo` | un par sous-style (`when`) : 124–140, 110–135, 106–130 | tempo (plage de BPM, un entier tiré) | labo : centile 10 moyen au plus haut tempo médian des sources de batterie |
| `tonalite` | la_ionian (3), sol_ionian (2), re_ionian (2), do_ionian (1), mi_ionian (1) | tonique et mode du premier air (grille relative transposée) | métier : tonalités courantes du style |
| `comping` | guitare_claire (3), guitare_sourdine (2), orgue (2), piano (1) | programme des accords | métier |
| `basse` | doigts (4), fretless (2), mediator (1) | programme de la basse | métier |
| `kit` | standard (4), room (2), electronique (1) | kit de la banque 128 | métier ; le GMD est joué sur un kit électronique Roland TD-11 |
| `voicing` | triades_serrees (4), ouvert (1) | famille de voicings du comping | métier |
| `registre` | normal (4), haut (1) | octave du comping | métier |
| `energie` | doux (1), normal (2), fort (1) | multiplicateurs d'intensité et de densité de base | service |
| `arc` | par sous-style (`when`) : defaut (3), orchestre (2), direct (1), montee (1) | arc : `[arc]` du profil (`steppers`) ou arc nommé de `session.toml` (`<arc>_<sous_style>`, étiquettes du sous-style) | service (aucun corpus ne donne l'arc d'un morceau) |

Les arcs nommés (`orchestre` : le comping et le kit changent de chorus en chorus et reviennent aux programmes de la session ;
`direct` : pas d'exposition ; `montee` : un cran par chorus) sont écrits dans `session.toml`, mêmes valeurs de service que
`arc.toml`. Tous les instruments sont des programmes General MIDI de GeneralUser GS (banque 0) et des kits de la banque 128
(0, 8, 16, 24, 25), vérifiés dans la banque ; aucune zone Odin (D1).

**Micro-timing par voix** (`performance.tracks.Percussion*.voices`, A6) : médianes de l'écart à la grille mesurées dans le
GMD (groupe 4/4 droit de `reggae`, pondérées par l'effectif), en **fraction de pas au tempo par
défaut du GMD (102 BPM)** : un pas = 15 000 / BPM ms ; les décalages mesurés en ms ne suivent donc pas exactement le tempo tiré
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

Entre graines : une des quatre boucles de la partie A et trois de la partie B, le plan de motifs de basse, les rythmes et phrases de comping, la source de batterie de chaque phrase (patterns de Dubroom, Groove2Groove, Lakh ou du GMD selon le sous-style) et leurs phrases, les relances. Entre chorus : l'arc (comping clairsemé puis dense, breaks, stop-time) ; la batterie n'a qu'un timekeeper (`hat`).

Mesuré en 019 (avant G4) par `harmonium-lab seed-variety --chorus 4` (16 graines × 4 chorus, `resumer_variete.py`) :

| Couche | Mesures changées d'un chorus au suivant | Paires de chorus identiques | Chorus distincts / graine | Suites distinctes (16 graines) | Distance graduée entre graines |
|---|---:|---:|---:|---:|---:|
| accompagnement | 98% | 0% | 4.0 | 16 / 16 | 57% |
| accords | 0% | 100% | 1.0 | 8 / 16 | 51% |
| basse | 2% | 46% | 2.0 | 16 / 16 | 89% |
| batterie | 91% | 0% | 4.0 | 16 / 16 | 28% |
| comping : rythme | 84% | 0% | 4.0 | 16 / 16 | 23% |
| comping : voicings | 89% | 0% | 4.0 | 16 / 16 | 95% |




## Limites

- **Sous-styles lus dans la grosse caisse** : aucune source ne les étiquette. Une pièce dont la grosse caisse tombe sur un autre motif (le seul temps 1, les temps 2 et 4,
  aucune : 21 % (Dubroom) à 40 % (Groove2Groove) des pièces lues) n'est dans aucun sous-style. `one_drop` ne s'appuie que sur Dubroom (10 pièces d'un collectif) et sur 4 pièces Band-in-a-Box (2 styles) : « juste » au mieux.
- **`rockers` mêle deux jeux** : Dubroom met la caisse claire sur le temps 3, Groove2Groove et Lakh sur 2 et 4 (« rock-reggae ») ; chaque phrase tient une seule source.
- **Tempo** : les tempos des sources sont ceux du fichier MIDI (noires) ; Dubroom compte parfois le one drop à la blanche (centile 90 écarté). Plage du profil 106–140 contre 83–121 avant G4 :
  les ballades et le roots lent (< 100) sont hors plage ; un hôte les obtient par `SetBpm`.
- **Pas d'orgue « bubble » couplé** (voir « Sous-styles »), pas de `roots` ni de `dancehall`, pas de reggae ternaire (12/8, triolets : autre nombre de pas).
- **Pas de retard sur le temps** (le micro-timing reggae n'est pas mesuré ici ; décalage par piste de basse et d'accords à 0).
- **Comping : vélocités, directions et accents** sont des règles de métier (Q0, Q1) ; les écarts qui restent sont ceux de tout le profil (vélocité étalée des sources séquencées, notes fantômes, tierce et
  septième ensemble, micro-timing du comping), non du sous-style.
- **Batterie** : vélocités et micro-timing de voix ceux du GMD (kit électronique Roland TD-11, niveaux recalés au kit de rendu) ; ni ride, ni crash, ni toms (voix absentes du profil).
- **Aucune écoute** : le mixage de 019 vaut pour les trois sous-styles ; à juger par William.
- **Manques du schéma** (comptes rendus B8 et R2-styles) : accords de puissance (« 5 »), options de basse d'A4
  (`walking.*` : notes fantômes, croches, notes répétées, arrivée) exclusives de `motifs` et de `templates` donc
  inutilisables avec des riffs, groupes de session indépendants (un kit « power » avec un tempo lent n'est pas exclu), boucle de grille fixe par air.
- **Licences** : Dubroom (CC BY-NC-SA) et Groove2Groove (CC BY-NC) : agrégats seulement ; statut à confirmer par le propriétaire.

## Grille par chorus (A7, `harmony.tour_variants = 4`)

La grille tirée une fois par air et tenue à chaque chorus (0 % de mesures d'accord changées d'un chorus au suivant) est
remplacée par un tirage par chorus : le chorus `n` joue le tirage `n mod 4` (le premier est celui de l'air). Mesuré par
`harmonium-lab seed-variety --chorus 4` (16 graines × 4 chorus ; avant → après) : accords changés d'un chorus au suivant
0 % → 55 %, paires de chorus identiques 100 % → 7 %, suites d'accords distinctes sur 16 graines 8 / 16 → 16 / 16 ;
basse changée (elle suit la fondamentale des accords) 7 % → 57 %. Poids et progressions de métier, aucun corpus de grilles.

## Régénérer

`session.toml`, `arc.toml`, `percussion.toml` et les blocs `# g4:début` … `# g4:fin` de `profile.toml` sont générés :
`python3 specs/021-sous-styles/g4/construire.py --refs <labo>/references/styles` (idempotent ; lit les références du labo, `make reggae-measures`, n'écrit rien dans le labo).
Les groupes d'habillage de 019 (tonalité, instruments, kit, voicing, registre, énergie) de `session.toml` sont conservés tels quels. Les patterns de batterie de 019
(`specs/019-bibliotheque-accompagnements/b8/generer.py gmd_reggae`, GMD seul) ne sont plus la source de `percussion.toml` : relancer ce script écraserait les sous-styles.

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
