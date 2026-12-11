# N1 — Profil `gmd_country` (phase 021)

> **Corrigé par `r2-reprises-batterie.md` (021/R2).** Les « mesures sans grosse caisse » (20 %, 16 %, 7 %) venaient d'une mesure du labo qui ne lisait pas la grosse caisse GM 35 ; remesuré : 0 % (`contemporary`, `two_step`), 1 % (`ballad`), 5 % (`bluegrass`). Les motifs du profil sont regénérés depuis `TUNING_VERSION` 46.

**Statut** : livré sur la branche `feat/021-country` (moteur) et `wquintal/021-n1-country` (labo), fusionné dans `feat/021-sous-styles` par I1 (`TUNING_VERSION` 37 de la phase ; `exposed` et `when` ajoutés, voir « Après la fusion de 021 » et `i1-integration.md`).
**Suite P4** : la référence du sous-style `train_beat` (groupe « Boom Chick ») était mal classée ; elle est corrigée et le sous-style refait (`p4-train-beat.md`, `TUNING_VERSION` 40). Les chiffres de `train_beat` de ce document sont ceux d'avant.
**Rien n'a été écouté** (aucun studio, aucun son) : William écoute avant de déclarer le style fini (liens plus bas).
Tout ce qui est « mesuré » vient d'une exécution de cette tâche sur la banque du labo (`main` du labo au 2026-12-06, banque L2/L3 : échelle corrigée par paires de styles).

## Ce qui est livré

| Où | Quoi |
|---|---|
| `profiles/gmd_country/` | 8 fichiers TOML **générés** + `README.md` (provenance, mesure → paramètre, limites) |
| `specs/021-sous-styles/n1/generer.py` | générateur : lit les JSON du labo et le GMD, réécrit le profil ; `mesures.json` : poids et parts de quinte retenus pour la basse |
| `profiles/README.md` | ligne du tableau « Profils distribués » et paragraphe N1 |
| `harmonium_core/tests/gmd_country_profile_tests.rs` | 10 tests de contrat (flux de snapshots) ; `gmd_country` ajouté aux listes de `gmd_session_profile_tests.rs` (habillage par graine) et `q0_straight_feel_tests.rs` (croches droites) |
| Labo `src/harmonium_lab/styles/country_build.py`, `make country-measures` | classement des 253 styles Band-in-a-Box de `country_bluegrass` par genre fin, mesures S1 par sous-groupe et motifs d'une mesure (degrés, vélocités, durées par pas) : `references/styles/country_<groupe>_{straight,ternary}.json`, `country-motifs.json`, `country-sous-groupes.json` |
| Labo `build.py` (`EXTRA_PROFILES`), `country_bluegrass.json` | `"profile": "gmd_country"` ; `references/styles-distance/gmd_country.json` |

Le harnais de déterminisme (`harmonium_determinism`) et `profile_files_tests` énumèrent `StyleProfile::distributed()` : aucun compteur codé en dur à changer (vérifié : seules les listes de `gmd_session_profile_tests` et `q0_straight_feel_tests` sont explicites, mises à jour). Aucun autre profil n'est touché (les flux de `main` sont inchangés : un profil ajouté n'entre dans aucun flux existant).

## Décision de nom

`gmd_country` : la batterie vient du style `country` du GMD (2 fichiers, 2 batteurs, « trop peu »), conformément au brief et aux autres `gmd_*`. La source principale **par volume** de la banque est XMIDI (genre grossier, confiance 0,60), puis Groove2Groove (étiquette fine mais éditeur unique, sorties Band-in-a-Box séquencées, CC BY-NC) et LMD : aucune n'est une « tradition » au sens du principe VII. Nom gardé ; raisons dans le README du profil.

## Sources et fiabilité

| Source | Rôle dans le profil | Fiabilité | Licence |
|---|---|---|---|
| GMD `country` | train beat (114 BPM, 73 mesures), backbeat lent (78 BPM, 47 mesures), 27 relances, micro-timing par voix | trop peu (beat), juste (fill) | CC BY 4.0 |
| Groove2Groove (Band-in-a-Box, 253 styles country/bluegrass, 1 407 pièces de basse) | plages de tempo, poids, rythmes et degrés de basse, rythmes de comping, patterns de batterie par sous-style | juste (un éditeur, séquencé) | **CC BY-NC 4.0, statistiques seules** — *à trancher par le propriétaire* (README du profil) |
| LMD (937 morceaux, confiance moyenne 0,84), XMIDI (4 647, 0,60), PDMX (19) | **aucune valeur dans le profil** ; sources de la mesure de distance et de comparaisons (kick absent des mesures : G2G 42 %, LMD 33 %, XMIDI 42 %) | juste | CC BY 4.0 / droits d'amateurs |

XMIDI (genre grossier) n'alimente rien. Les sous-styles viennent du genre fin de l'éditeur (`styles.tsv`) : `Bluegrass`, `Boom Chick`, `Country Ballad`, `Country Classic`, `Country Contemporary` (premier qui s'applique), feel déclaré par l'éditeur (`ev8`/`ev16` droit, `sw8`/`sw16` ternaire).

## Sous-groupes mesurés (G2G)

| Groupe | Feel | Styles | Pièces de basse | Tempo nominal p10 / p50 / p90 | Variante du profil |
|---|---|---|---|---|---|
| contemporary | droit | 64 | 588 | 90 / 110 / 140 | `contemporary` |
| classic | droit | 50 | 198 | 100 / 135 / 170 | `two_step` |
| ballad | droit | 44 | 203 | 70 / 85 / 120 | `ballad` |
| bluegrass | droit | 13 | 52 | 85 / 140 / 165 | `bluegrass` |
| boom_chick | droit | 3 | 12 | 125 / 125 / 135 | `train_beat` (avec le GMD) |
| classic, bluegrass, ballad, contemporary, autre | **ternaire** | 36 + 13 + 8 + 6 + 11 | 196 + 48 + 28 + 24 + 38 | 90–195 | **aucune** : D1 (12 pas), profil à part |

Les feels ternaires pèsent 24 % de la banque G2G (334 pièces sur 1 407), 26 % de LMD : c'est la limite principale du profil.

## Valeurs : mesuré ou règle de métier

| Paramètre | Valeur | Statut |
|---|---|---|
| Plages de tempo des sous-styles, plage du profil 70–165, défaut 115 | p10–p90 nominal du groupe ; médiane G2G 115 | **mesuré** |
| Poids des sous-styles (6 / 2 / 2 / 1 / 1) | parts de pièces (588 / 198 / 203 / 52 / 12), relevées pour les petits groupes | mesuré + service |
| Basse : rythme, durée, vélocité par pas ; poids des motifs ; part de quinte | un gabarit par motif (≥ 0,8 %, 10 au plus), deux variantes (fondamentale / alternée) ; poids = part du motif ; alternée = 2 × part de quinte aux pas autres que le 1 | **mesuré** ; accents ×1,9 (règle de Q0) |
| Basse : fenêtre 29..43 | registre mesuré | mesuré |
| Comping : rythmes, durées, vélocités par pas, poids | un motif par rythme (≥ 0,8 %, 12 au plus) | **mesuré** ; accents ×1,7 ; phrases : règle de métier |
| Batterie `contemporary`, `two_step`, `ballad` | motifs à quatre rôles de la banque (≥ 2 styles, ≥ 0,8 %, ≥ 4 attaques), trois niveaux, coups fantômes à la fréquence par pas (≥ 0,25 au niveau 1, ≥ 0,08 au niveau 2) | **mesuré** ; vélocité des voix, valeur des fantômes : service |
| Batterie `train_beat`, `ballad` (20 %) | GMD par pas (seuils de `gmd_pop`) ; le poids du GMD dans `ballad` : service | **mesuré** (1 batteur chacun) |
| Batterie `bluegrass` | couples grosse caisse / caisse claire de S1 (≥ 3 %) sur charleston en croches, mesure muette 7 % ; sans relance | mesuré (les motifs à quatre rôles n'existent pas, ≤ 2,7 %) |
| Relances | 3 groupes du GMD (seuil de L2 relâché de 3 à 2 fichiers), copiées par étiquette sauf `bluegrass` | mesuré |
| Micro-timing | médianes du GMD country (kick −0,126, caisse claire −0,135, charleston −0,10/−0,16 pas à 115 BPM) ; `jitter` 0,06 (Q0) | mesuré ; jitter : Q0 |
| Grilles par défaut (8 boucles de 8 mesures), tonalités (sol do ré la mi fa si♭), instruments (acier 25, claire 27, piano 0, honky-tonk 3, banjo 105 ; basses 32, 33, 34 ; kits 0, 8, 40, 16), voicings, registre, énergie, arcs, mixage, strum | — | **règles de métier** (dites telles) |

Programmes vérifiés dans le `phdr` de GeneralUser GS (`assets/GeneralUser-GS.sf2`, banque 0 : 0 Grand Piano, 3 Honky-Tonk Piano, 25 Steel Guitar, 27 Clean Guitar, 32/33/34 basses, 105 Banjo ; banque 128 : Standard 1, Room, Power, Brush). Aucun Odin.

Constats de la mesure qui surprennent (dits dans le README) : (1) **20 % des mesures de `contemporary` n'ont pas de grosse caisse** (16 % `two_step` et `ballad` ; G2G 42 %, LMD 33 %, XMIDI 42 % toutes sources) : le profil les joue au poids mesuré ; (2) la basse est sur la fondamentale au premier temps 72 à 78 % du temps ; (3) le comping est à une note dans 34 à 41 % des attaques, le moteur n'en joue pas moins de trois ; (4) le bluegrass n'a presque pas de mesures de batterie communes à deux styles.

## Distance généré ↔ banque (`make styles-distance`, 16 graines × 48 mesures)

Banque : `references/styles` de `main` du labo (L2/L3, échelle par paires de styles) ; moteur : cette branche, binaire `release`. Commande :

```sh
make styles-distance ENGINE_DIR=<worktree moteur> ENGINE_BIN=<cible>/release/harmonium-cli STYLES_DIST_OUT=target/n1-distance \
     STYLES_DIST_ONLY="country_bluegrass pop"
```

| Profil | basse | comping | batterie | mise en place | **moyenne** | grille utilisateur |
|---|---|---|---|---|---|---|
| `gmd_country` (réf. `country_bluegrass`) | 1,30 | 1,22 | 1,00 | 0,84 | **1,09** | 1,15 |
| `gmd_pop` (réf. `pop`), même exécution | 1,16 | 1,34 | 1,49 | 0,83 | **1,20** | 1,25 |

Objectif (≤ distance de `gmd_pop`, 1,19–1,20 sur la banque agrandie) : **atteint** (1,09 ; 1,15 en grille utilisateur). Par source (`gmd_country`, grille par défaut) :

| couche | `groove2groove` | `lmd` | `pdmx` | `xmidi` | couche |
|---|---|---|---|---|---|
| basse | 0,69 | 1,77 | 1,48 | 1,26 | 1,30 |
| comping | 1,27 | 1,35 | 1,05 | 1,20 | 1,22 |
| batterie | 0,73 | 1,05 | 1,31 | 0,89 | 1,00 |
| mise en place, tempo, swing | 1,14 | 0,53 | 0,59 | 1,10 | 0,84 |

Plus grands écarts restants : comping — tierce présente (1,00 contre 0,50–0,70) et fondamentale présente (1,00 contre 0,51–0,67) : le moteur joue toujours au moins une triade ; comping — écart à la grille médian −15 ms (alignement sur la batterie, règle de Q0) contre 0 de la banque séquencée ; comping — écart-type de vélocité (10 contre 13–25) ; basse — étendue du registre (11 contre 14–39 demi-tons). Détail par métrique : `harmonium_lab/references/styles-distance/gmd_country.json`.

Itérations (avant correction de l'échelle par `main`, mêmes réglages relatifs) : première version 1,31, puis voicings serrés, fenêtre de basse 29..43, 10 gabarits de basse et 12 motifs de comping par sous-style, accents étirés : 1,29. Sur la banque corrigée : 1,09.
**Sous-styles** : la distance de chaque sous-style à son groupe de la banque n'est pas mesurée ici (le CLI de `main` n'a pas `--force-variant`). Les cinq références `country_<groupe>_straight.json` portent `profile` et `engine_variants` : après la fusion de 021/M1, `make styles-distance STYLES_DIST_ONLY="country_contemporary_straight country_classic_straight country_ballad_straight country_bluegrass_straight country_boom_chick_straight"` les compare (échec signalé, code 3, avec un binaire sans `--force-variant`, vérifié).

## Après la fusion de 021 (M1) — les deux premiers points sont faits par I1 (le banjo est aussi couplé), le troisième reste ouvert

- Exposer le groupe **`sous_style`** : `[session] exposed = ["sous_style"]` dans `session.toml` (variantes ordinaires aujourd'hui, noms : `contemporary`, `two_step`, `ballad`, `bluegrass`, `train_beat`). Libellés training : `styles.gmd_country.variants.sous_style.<nom>`.
- Rendre les groupes `kit`, `energie` (et éventuellement `comping`) **conditionnels** à `sous_style` (`when`) : balais seulement pour `ballad` et `two_step`, power pour `contemporary`, banjo pour `bluegrass`, énergie haute interdite pour `ballad`. Aujourd'hui les groupes sont indépendants.
- Une variante `bluegrass` sans batterie demanderait de taire les pistes de percussion par variante (non prévu par M1) ; la variante joue une batterie légère.

## Ligne à ajouter à la table iReal (`t1-usage-training.md` § 2)

| Style iReal | Profil | Couv. | Plage (BPM) | Remarque |
|---|---|:-:|---|---|
| Country, Country Rock, Country Pop, Nashville, 2 Beat, Two-Step | `gmd_country` (`sous_style` = `contemporary`, `two_step`) | ✓ / ~ | 70–165 | `Country` → `contemporary` par défaut ; `Country 2 Beat` / `Two-Step` → `two_step` (si le sélecteur expose `sous_style`) |
| Country Ballad, Country Waltz (3/4 exclu) | `gmd_country` (`sous_style` = `ballad`) | ✓ (4/4) | 70–120 | la valse country en 3/4 reste `gmd_jazz_waltz` ; honky-tonk shuffle et 2-beat swing (ternaires) : **non couverts**, repli `gmd_country` à croches droites ou `gmd_blues_shuffle` |
| Bluegrass | `gmd_country` (`sous_style` = `bluegrass`) | ~ | 85–165 | batterie légère (le bluegrass réel est drumless), comping en « chop » ; pas de banjo ni mandoline imposés |
| Train Beat, Boom Chick | `gmd_country` (`sous_style` = `train_beat`) | ~ | 110–135 | train beat du GMD (un batteur) |

À retirer de la ligne « Pop, Smooth, Country, Bluegrass → `gmd_pop` » les mots Country et Bluegrass, et de § 6 (« pas de profil country »).

## Écoute (William) — liens, non ouverts

Graines (sous-style tiré, tempo, tonalité) ; ouvrir en pause par défaut :

| Sous-style | Liens |
|---|---|
| `contemporary` | `harmonium://open?profile=gmd_country&seed=4` (121 BPM, ré, guitare claire) · `seed=5` (133, fa) · `seed=8` (109, mi, guitare acier) |
| `two_step` | `seed=3` (154, si♭, piano) · `seed=12` (163, la, guitare acier) |
| `ballad` | `seed=13` (110, sol, acier) · `seed=16` (100, mi, honky-tonk) |
| `bluegrass` | `seed=6` (145, sol, banjo) · `seed=19` (96, ré, acier) · `seed=20` (153, do, acier) |
| `train_beat` | `seed=17` (130, sol, piano) · `seed=18` (131, ré, acier) · `seed=22` (118, mi, piano) |

(Les graines viennent d'un export hors ligne ; elles dépendent du profil final : `harmonium-cli --style gmd_country --export --seed <n>` redonne le sous-style tiré.) À écouter en particulier : les mesures **sans grosse caisse** de `contemporary` ; l'alternance fondamentale-quinte de `two_step` et `bluegrass` ; le train beat à doubles croches ; le strum de guitare sous piano (roulé de 7 ms) ; la cohabitation d'un kit « power » avec une ballade.

## Limites

- Feels ternaires (24 % de la banque) non couverts ; valse country : `gmd_jazz_waltz`.
- Un seul éditeur synthétique pour les motifs ; deux batteurs pour le GMD ; aucune écoute.
- Comping : jamais moins de trois notes ; pas de comping « boom » (note de basse) distinct de la basse ; pas d'approche de basse vers l'accord suivant ni de quinte au premier temps.
- Vélocités étirées (règle de Q0), mixage non calé, groupes de session indépendants.
- **Licence** : G2G est CC BY-NC (statistiques seules) : décision du propriétaire sur l'usage de ces agrégats dans un profil MIT OR Apache-2.0.

## Acceptation

Voir l'état final dans le message de rendu de la tâche (résultats des commandes d'acceptation).
