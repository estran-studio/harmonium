# P4 — `train_beat` de `gmd_country` (phase 021, boucle d'évaluation)

> **Corrigé par `r2-reprises-batterie.md` (021/R2).** La prémisse « sans grosse caisse » de cette page est fausse : la mesure du labo ne lisait pas la grosse caisse GM 35. Le groupe « Train Beat » joue 2,87 coups de grosse caisse par mesure (vélocité 84,8) ; le profil les rejoue depuis `TUNING_VERSION` 46. Les tableaux ci-dessous sont gardés comme historique de la mesure d'alors.

**Statut** : branche `feat/021-train-beat` (base `main` `512b0ac`), `TUNING_VERSION` 40 (39 est pris par la PR mambo). Labo : branche locale `wquintal/021-p4-train-beat`
(rebasée sur le `main` du labo avec L5, **non poussée** : le générateur lit `references/styles/country_train_beat_straight.json` et `country-motifs.json` de cette branche).
**Rien n'a été écouté** (aucun studio, aucun son) : William écoute avant la fusion (liens plus bas). Méthode : celle de [`p2-percussions-latines.md`](p2-percussions-latines.md)
et de `boucle-evaluation.md` (référence classée → L3 → L4 → règle des 0,05 → écoute).

## 1. La référence était mal classée

`i1-integration.md` : `train_beat` était « le plus loin de sa référence » (batterie 2,24). La cause est d'abord la référence, pas le profil.

| | ancienne référence `country_boom_chick` | nouvelle référence `country_train_beat` |
|---|---|---|
| Règle | genre de l'éditeur « Boom Chick » (`Other Genres`) | **nom long** de l'éditeur : « … Train Beat » |
| Styles | `CHET` (Chet Atkins), `C_JUDDS` (Judds), `c~brushs` (« Contemporary Country Brushes ») | `C_VINCE` (« Medium Tempo Train Beat », 110 BPM), `C_VINCE2` (« Country Boogie Train Beat », 165 BPM) |
| Pièces | 12 (3 styles) | 8 (2 styles) |
| Caisse claire | 3,45 coups par mesure (2 et 4 ; croches pour un seul style) | **9,1** par mesure, croches ou doubles croches continues, vélocité 44,5 |
| Grosse caisse | 0 | 0 |
| Charleston | 3,1 par mesure (ride 0,5) | 0,98 (pas 0 et 8, vélocité 70,6) |

Mesure par style (16 pas, Groove2Groove, mêmes fonctions que le labo) : `C_VINCE` caisse claire 11,1 par mesure (doubles croches avec trous, vélocité 44) ; `C_VINCE2` caisse claire en croches
(7,3, vélocité 45) et charleston en 1 et 3 ; `CHET` charleston en noires, caisse claire rare (vélocité 31) ; `C_JUDDS` caisse claire en 2 et 4 (vélocité 95) : **ce ne sont pas des train beats**.
`NR_DIRK+` (« Train-Beat Nashville Rock ») a bien la figure mais L2 le classe `rock` : exclu (la banque n'est pas retouchée à la main). `C~JCASH` (« Jcash », caisse claire en doubles croches, 11,5)
n'a pas « train beat » dans son nom : hors règle (la règle est le nom de l'éditeur, pas la figure, pour ne pas choisir la cible d'après ce qu'on veut y mesurer).

Règle documentée (`harmonium_lab/src/harmonium_lab/styles/country_build.py`, `OVERLAYS`, `MIN_STYLES`, `references/styles/banque.md`) : groupe **transversal** (ces styles restent aussi dans leur groupe de genre
`classic`, dont la référence, donc `two_step`, ne bouge pas) ; motifs vus dans ≥ 1 style (le groupe n'en a que deux ; les motifs de `C_VINCE` et `C_VINCE2` n'ont presque rien en commun : 0,5 % des mesures
avec la règle ≥ 2). `boom_chick` garde son fichier, sans `profile` ni `engine_variants`. **Mince** : 2 styles, 8 pièces, un éditeur, aux balais — dit tel quel ; le verdict de L4 en tient compte.

## 2. Diagnostic (profil de `main`, nouvelle référence, `make styles-distance`, 16 graines × 48 mesures)

| couche | ancienne réf. | nouvelle réf. (même profil) |
|---|---|---|
| basse | 0,50 | 0,67 |
| comping | 1,33 | 1,68 |
| **batterie** | 2,36 | **2,23** |
| mise en place | 0,72 | 0,45 |
| moyenne | 1,23 | 1,26 |

Batterie (profil de `main` → cible) : le profil jouait le **train beat du GMD** seul (un batteur, Roland TD-11) : grosse caisse sur les 4 temps **3,5 coups par mesure contre 0**, caisse claire **15,5 contre 9,1**
(doubles croches pleines contre des figures à trous), charleston au pied 3,4 contre 0, **vélocité de la caisse claire 98,7 contre 44,5**, couverture des motifs 0,0 contre 0,98 (le GMD tient des mesures toutes
différentes). Famille vélocité plafonnée (4,0). Le juge L4 (`make judge`) disait le kit **gênant** : couper le kit fait *monter* P(Country) de 1,25 logit (références : −2,57).
Motifs de la banque pour `train_beat` : aucun avant P4 (le groupe « Boom Chick » n'a pas de mesure de batterie ≥ 4 attaques commune à deux styles) : le sous-style était 100 % GMD.

## 3. Changements (un commit par étape)

1. **Batterie** (`generer.py`, `percussion.toml`) : motifs du groupe « Train Beat » ; la **caisse claire est le timekeeper** (comme dans le fichier du GMD) et passe au niveau 0, la charleston (1 et 3) et le ride au niveau 1 ;
   **vélocité = moyenne mesurée du rôle dans le motif** (≈ 45, 0,47 du niveau de la voix ; charleston 70) au lieu de 1,0 ; **coups fantômes seulement au niveau de densité 2** pour ce sous-style (`ghost_density`; la banque répète la même mesure :
   couverture 0,98, retard 1 : 0,64 ; des fantômes tirés au sort au niveau 1 donnaient 0,14 et 0,25 ; le cadran de l'hôte attend que le niveau 2 joue plus que le 1, le test `le_cadran_batterie…` l'a révélé) ; le train beat du **GMD est retiré** de `train_beat` (ses relances restent) ; les patterns de la banque passent avant ceux du GMD
   dans la liste, défaut de l'alternance de phrases (« motif 1, motif 1, motif 2, motif 1 » prend les deux premiers patterns d'une étiquette : le GMD s'y glissait trois mesures sur quatre malgré un poids de 1 ‰).
2. **Comping** du même groupe (1,68 → 1,34). **Basse inchangée** (groupe `Boom Chick`) : calée sur le groupe « Train Beat » elle s'éloigne (0,67 → 0,76 : durées, vélocités), ce que la règle des 0,05 refuse.
3. `TUNING_VERSION` 40 ; `profile_d2_main.json` : seule l'étiquette change ; `contemporary`, `two_step`, `ballad`, `bluegrass` : **MIDI identiques octet pour octet** (16 graines × 32 mesures, binaire de `main` contre ce binaire) ; aucun autre profil touché.
4. Labo : cible du juge `gmd_country:train_beat` (données : Country, Honky Tonk ; proches Bluegrass, Country Rock, Hillbilly, Rockabilly, Folk Rock, Folk, Country Blues ; références = les 8 pièces du groupe), test.

### Essais intermédiaires (batterie, comping de `main`, distance L3 de la batterie)

| état | batterie |
|---|---|
| profil de `main` | 2,23 |
| motifs de la banque, GMD à 60 % du poids, caisse claire en timekeeper, vélocité mesurée | 1,40 |
| idem, GMD à 20 % | 1,31 |
| idem, GMD à 0 (poids 1) | 1,23 (répétition 2,7 : fantômes aléatoires) |
| + alternance corrigée (GMD après la banque), GMD à 10 % | 1,07 |
| + sans fantômes aléatoires, GMD à 10 % | 0,59 |
| + sans fantômes aléatoires, GMD retiré (**retenu**) | **0,37–0,40** |

Le juge ne départage pas GMD à 10 % et GMD retiré (P(cible) 0,30 % dans les deux cas, ratio 0,33 / 0,34) : la distance L3 tranche pour le retrait ; un train beat joué dur (96) entre des phrases aux balais (45) n'aurait pas de sens
dans la même pièce. Décision conservatrice : retrait, notée ici ; le GMD reste à 20 % dans `ballad`.

## 4. Après : L3 (`make styles-distance`, 16 graines × 48 mesures)

`train_beat` contre `country_train_beat` :

| | basse | comping | batterie | mise en place | moyenne |
|---|---|---|---|---|---|
| avant, ancienne référence | 0,50 | 1,33 | 2,36 | 0,72 | 1,23 |
| avant, nouvelle référence | 0,67 | 1,68 | 2,23 | 0,45 | 1,26 |
| **après** | 0,67 | **1,34** | **0,40** | 0,45 | **0,72** |
| grille utilisateur : avant → après | 0,80 → 0,81 | 1,66 → 1,34 | 2,02 → 0,40 | 0,45 → 0,45 | 1,23 → 0,75 |

Batterie par métrique (défaut) :

| métrique | avant | après | référence |
|---|---|---|---|
| grosse caisse, coups par mesure | 3,54 | 0,18 (relances du GMD) | 0 |
| caisse claire, coups par mesure | 15,47 | 9,59 | 9,14 |
| charleston fermée | 0 | 0,86 | 0,98 |
| charleston au pied | 3,37 | 0 | 0 |
| vélocité de la caisse claire | 98,7 | 46,8 | 44,5 |
| mesures sans grosse caisse | 0,10 | 0,94 | 1,00 |
| couverture des motifs de caisse claire | 0,00 | 0,92 | 0,98 |
| répétition (retards 1 / 2 / 4 / 8) | 0,86 / 0,84 / 0,84 / 0,84 | 0,70 / 0,55 / 0,28 / 0,26 | 0,64 / 0,61 / 0,60 / 0,60 |

Familles de la batterie : densité 1,33 → 0,14, figures 2,26 → 0,11, répétition 1,34 → 1,11, vélocité 4,0 → 0,25. **Reste** : la répétition aux retards 4 et 8 (0,28 contre 0,60 : le moteur change de mesure d'une phrase de quatre mesures
à l'autre, la banque garde la même sur de longues suites), la grosse caisse des relances du GMD (0,18 par mesure).

Autres sous-styles (moteur de `main` → ce moteur, même banque) : **tous les deltas à +0,000** (`contemporary` 0,890, `two_step` 1,050, `ballad` 0,952, `bluegrass` 0,939 ; profil complet 1,141, grille utilisateur 1,176).

## 5. Après : juge L4 (`make judge`, MAEST, 16 graines × 32 mesures, cible `gmd_country:train_beat`)

| | P(cible) moyenne | rang médian /400 | ratio calibré [IC90] | verdict | famille (ratio) | cause désignée |
|---|---:|---:|---|---|---:|---|
| avant | 0,20 % | 201 | 0,23 [0,08 ; 0,42] | échoue | 2,04 | kit **suspect** : couper le kit fait monter P de +1,25 logit |
| après | **0,34 %** | **124** | **0,38** [0,19 ; 0,54] | **limite** | 1,53 | kit sous-contributeur (écart 2,25 logit) ; le kit pèse −0,31 logit, neutre |

Références : 8 pièces, P(cible) médiane 0,89 % ; le juge les entend comme *Synth-pop / Novelty / Pop Rock* (non comme du Country) : **mesure à faible portée**, comme pour les latins (P2) ; elle confirme le sens (le kit du GMD gênait,
la batterie de la banque ne gêne plus) mais n'est pas une preuve. Le moteur est entendu *Soundtrack / Experimental / Easy Listening* (sans mélodie ni voix, rendu GM).

## 6. Règle d'acceptation (`make style-check PROFILE=gmd_country ALL_EXPOSED=1 …`, labo rebasé sur `main`)

**PASSE.** 49 lignes L3 « passe » et une ligne L4 « passe » ; seules bougent les lignes `train_beat` :

| couche | grille | avant | après | delta | verdict |
|---|---|---:|---:|---:|---|
| basse | défaut | 0,669 | 0,667 | −0,002 | passe |
| comping | défaut | 1,679 | 1,339 | −0,339 | passe |
| batterie | défaut | 2,232 | 0,403 | −1,829 | passe |
| mise en place | défaut | 0,449 | 0,449 | +0,000 | passe |
| moyenne | défaut | 1,257 | 0,715 | −0,543 | indicatif |
| basse | utilisateur | 0,804 | 0,805 | +0,001 | passe |
| comping | utilisateur | 1,662 | 1,339 | −0,323 | passe |
| batterie | utilisateur | 2,017 | 0,396 | −1,621 | passe |
| mise en place | utilisateur | 0,449 | 0,449 | +0,000 | passe |

L4 : `gmd_country:train_beat` P(cible) 0,2 % [0,09 ; 0,4] → 0,3 % (+0,13 pt), juge échoue → limite : passe. `contemporary`, `two_step`, `ballad`, `bluegrass` et le profil sans variante : delta +0,000 partout.

## 7. Acceptation du moteur

`cargo test --workspace -q --no-fail-fast` (35 binaires de tests, 0 échec) ; `cargo test -p harmonium --features odin` ; `make bevy/test` ; `cargo check -p harmonium_studio` ; `make lint` (clippy, dont bevy et studio) ;
`cargo +nightly fmt --all -- --check` ; `harmonium_determinism/scripts/run.sh` (wasm-bindgen 0.2.108 installé) : natif = wasm, **201 / 201 fichiers identiques**. Tous au vert. Les goldens (`harmonium_host/tests/golden_measures`, `main_golden_*`) ne changent pas
(aucun ne joue `gmd_country`) ; `profile_d2_main.json` : étiquette seulement.

## 8. Écoute de William (à ouvrir par William, en pause)

`harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-train-beat/harmonium/profiles/gmd_country&seed=<n>` puis, dans le REPL du studio, `variant sous_style train_beat`.
Graines : 17, 18, 22 (celles de `n1-country.md`) ; tirage libre sinon. À écouter : la caisse claire continue aux balais (croches de `C_VINCE2`, doubles croches à trous de `C_VINCE`) **sans grosse caisse** ; son niveau relatif au comping ;
le comping en croches et doubles croches (7,4 attaques par mesure, au moins trois notes par attaque : le moteur ne joue pas la note seule) ; la basse (alternance fondamentale-quinte de `Boom Chick`) ; les relances du GMD (grosse caisse, toms) sur ce fond doux ;
si le kit `standard` ou `room` rend assez « balais » à la vélocité 45 (le kit `balais` n'est pas imposé à `train_beat`).

## 9. Limites et décisions sans William

- Référence mince (2 styles, 8 pièces, un éditeur, aux balais séquencés) ; le train beat **humain** du GMD (un batteur) est abandonné pour une cible séquencée : l'écoute tranche. Le remettre = redonner une part au GMD dans `GMD_SHARE` (`generer.py`).
- Basse : celle de `Boom Chick` (0,67 contre cette référence, pas mieux) ; le tempo du sous-style reste 110–135 (la référence nominale monte à 165 avec `C_VINCE2`).
- Comping : jamais moins de trois notes (45 % de notes seules dans la banque), registre trop haut (62,7 contre 54), tierce et fondamentale toujours présentes.
- Le juge ne reconnaît pas ses propres références comme du Country : verdict à lire comme un sens, non une mesure absolue.
- Course dans `make styles-distance` : deux tâches du même profil réécrivent `usergrid/<profil>` en parallèle (`OSError: Directory not empty`) ; contournée avec `STYLES_DIST_JOBS=1` (non corrigée : hors périmètre).
- Reproduire : `<labo>/.venv/bin/python specs/021-sous-styles/n1/generer.py --lab <labo P4>` (labo sur `wquintal/021-p4-train-beat`) ; `make style-check PROFILE=gmd_country ALL_EXPOSED=1 ENGINE_DIR=<ce worktree> ENGINE_BIN=<ce worktree>/target/release/harmonium-cli PROFILES_DIR=<ce worktree>/profiles`.

## 10. Correction après la CI

La CI a refusé deux tests de `gmd_country_profile_tests.rs` que ma vérification locale n'avait pas vus (mon dépouillement du journal était incomplet : erreur de ma part) : (1) le contrat « train beat = grosse caisse sur les quatre temps et caisse claire en doubles croches » décrivait le fichier du GMD : réécrit en `le_train_beat_joue_la_caisse_claire_continue_a_vitesse_de_balais_sans_grosse_caisse` (≥ 90 % des mesures de caisse claire continue sans grosse caisse, vélocité moyenne 35–60) ; (2) le cadran de densité (`le_cadran_batterie_de_l_hote…`) exigeait que le niveau 2 joue plus que le niveau 1, ce que le train beat sans coups fantômes ne faisait pas (623, 702, 702) : les coups fantômes de caisse claire reviennent **au niveau 2 seulement** (aux fréquences par pas de la banque ≥ 0,08). L3 inchangé (la mesure est au niveau 1 : batterie 0,40, comping 1,34, basse 0,67), `TUNING_VERSION` 40.
