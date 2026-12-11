# G3 — `wjazzd_swing` : quatre sous-styles (`slow`, `medium`, `medium_up`, `up_tempo`)

Date : 2026-12-11. Branche `feat/021-swing` (partie de `main` à `0d52986`), `TUNING_VERSION` 41 → **44** (numéro réservé). Labo : branche `wquintal/021-g3-swing` (non poussée). Profil touché : `wjazzd_swing` seulement (`session.toml`, README) ; aucun code moteur (un commentaire de `command.rs`, la documentation et des tests).

## Ce qui est livré

| Avant (B1) | Après (G3) |
|---|---|
| groupe `rythme` : 13 variantes qui fixent ensemble tempo, kit et arc ; l'hôte choisissait **une graine** | groupe exposé **`sous_style`** (`slow` 5, `medium` 7, `medium_up` 7, `up_tempo` 8) ; `tempo`, `kit` et `arc` en dépendent par `when` ; l'hôte **impose** `ForceSessionVariantNamed { group: "sous_style", name }` |
| 7 groupes, 19 656 habillages | 10 groupes ; mêmes plages de tempo (100-118, 122-142, 148-186, 192-225 / 232-265), mêmes poids, mêmes couples kit-arc |

- `tempo` : une plage par sous-style (`up_tempo` en garde deux, poids 5 et 3). `kit` : slow balais 3 / baguettes 2, medium balais 1 / baguettes 6, medium_up et up_tempo baguettes. `arc` couplé au sous-style **et** au kit : un arc aux balais ne se joue qu'aux balais ; `up_tempo` joue `rapide`. Les variantes « balais » des sous-styles où le kit aux balais n'est pas tiré (medium_up, up_tempo) ne servent qu'à garder tout couple tirable (D3, décision 1 de M1).
- **Les groupes dépendants sont déclarés après les indépendants** : le flux de tirage d'un groupe dérive de son rang ; ainsi, pour une graine donnée, la classe de tempo, la tonalité, le comping, la basse, les voicings, le registre et l'énergie sont **ceux d'avant G3** (vérifié : mêmes classes sur 200 graines, 62 / 52 / 52 / 34). Seuls le tempo dans la plage, le kit et l'arc de la classe sont retirés.
- `SetBpm` de l'hôte gagne sur le tempo de la variante ; le swing suit la courbe JTD (inchangée, `swing.toml`). `sous_style`, `tempo`, `kit`, `arc` et `tonalite` ne se changent pas à chaud (testé) ; `comping`, `basse`, `voicing`, `registre`, `energie` oui.
- Tests (`wjazzd_swing_profile_tests.rs`, 19 verts) : les anciens adaptés (`seed_with(groupe, nom)`, 10 groupes par tirage), plus quatre : groupe exposé et poids sur 200 graines ; chaque sous-style imposé joue dans sa plage avec un kit et un arc cohérents (64 graines) ; imposition hors condition ; swing du sous-style ; changement à chaud refusé.

## Pas de sous-style `two_feel` (décision conservatrice)

« Swing Two/Four » alterne deux temps et marche **par section** : le schéma n'a le feel que par chorus (`bass_feel` d'une variante d'arc). Les sources ne justifient pas non plus un sous-style : part de mesures de basse à au plus deux attaques, moyenne par pièce, FiloBass 3-7 % selon la classe de tempo, McKenzie 6-13 %, RWC 8-19 %, PDMX 10-22 %, Groove2Groove (rendus d'un seul éditeur) 17-40 % ; aucune classe de tempo n'en est un régime propre, et aucune pièce humaine n'est majoritairement à deux temps (FiloBass 0 %, McKenzie 1,5 %). `wjazzd_twobeat` (WJazzD `TWOBEAT`) est un répertoire de 1925-1941. Les arcs `exposition_*` (chorus 1 et retombée à deux temps) restent la règle de métier de B1, inchangée. **À signaler** : sur un air complet, deux chorus sur quatre sont à deux temps dans la plupart des arcs, contre 3 à 20 % des mesures dans les sources ; à décider avec l'écoute.

## Références par sous-style (labo)

`make swing-measures` (`styles/swing_build.py`, tests `tests/test_swing_build.py`) répartit les pièces classées `swing` de la banque (mêmes sources et règles que `swing.json`, tranches de L2 reprises) **par tempo de la pièce** : `swing_slow` (90 à < 120 BPM), `swing_medium` (120 à < 145), `swing_medium_up` (145 à < 190), `swing_up_tempo` (≥ 190). Chaque JSON porte `profile`, `engine_variants = {"sous_style": <classe>}` : `make styles-distance` les rend avec `--force-variant`. Sources séparées, jamais sommées ; **XMIDI écartée** (tempo 119-120 presque partout, défaut des fichiers) ; sous 90 BPM, hors plage du profil (domaine de `wjazzd_ballad`) : 30 solos de WJazzD écartés ; tempo nominal du style pour Groove2Groove. Les références sont régénérées avec le correctif `drum_role` (GM 35 / 41) de G4.

Pièces par classe (slow / medium / medium_up / up_tempo) : WJazzD 27 / 60 / 70 / 145 ; JTD 56 / 172 / 334 / 642 ; FiloBass 8 / 10 / 12 / 18 ; McKenzie 16 / 37 / 28 / 3 ; Groove2Groove 104 / 84 / 164 / 192 ; LMD 19 / 23 / 15 / 2 ; PDMX 9 / 19 / 12 / 11 ; GMD 2 / 2 / 4 / 8 ; RWC 2 / 4 / 3 / 7 ; GuitarSet jazz (proxy) 6 / 12 / 12 / 6. Les classes extrêmes sont de fiabilité « juste » par couche (up_tempo : McKenzie et LMD à 3 et 2 pièces).

## Mesure (L3, `make style-check`, 64 graines × 176 mesures = quatre chorus de l'arc)

Matrice « sous-style généré (lignes) × référence (colonnes) », moyenne des couches mesurées (harmonie : non mesurée sous un sous-style, la grille par défaut n'en change pas) :

| généré \ référence | `medium` | `medium_up` | `slow` | `up_tempo` |
|---|---:|---:|---:|---:|
| `medium` | **1,18** | 1,35 | 1,44 | 1,44 |
| `medium_up` | 1,30 | **1,12** | 1,46 | 1,34 |
| `slow` | 1,34 | 1,40 | **1,30** | 1,47 |
| `up_tempo` | 1,41 | 1,33 | 1,51 | **1,13** |
| profil de `main`, sans imposition | 1,24 | 1,18 | 1,40 | 1,27 |

**Critère : chaque sous-style est plus proche de sa référence que des autres — tenu sur la moyenne** (marge la plus faible : `slow` 1,30 contre 1,34 pour `medium`). Avant / après (distance à la référence de la classe : `main` sans imposition → sous-style imposé) : medium 1,24 → 1,18 ; medium_up 1,18 → 1,12 ; slow 1,40 → 1,30 ; up_tempo 1,27 → 1,13.

**Par couche : seule « mise en place, tempo, swing » discrimine** (diagonale la plus basse : 0,92 / 0,76 / 1,07 / 0,63 ; hors diagonale 1,41 à 2,07). Basse, comping et batterie ne départagent pas les classes : les références de ces couches diffèrent peu d'une classe à l'autre (comping : la plus proche est `medium_up` pour toutes les lignes ; basse : `up_tempo` pour trois lignes, `medium_up` pour la ligne `up_tempo` ; batterie : `medium`, sauf `slow` qui préfère sa référence, 1,20 contre 1,24). Ce que les sous-styles changent en plus du tempo et du swing (kit aux balais, arc) est règle de métier, pas mesure. Écarts connus et inchangés, communs au profil : comping 1,6-1,8 (attaques par mesure 1,6 contre 4-9 dans les sources), basse à étendue de 11 demi-tons.

### Le profil sans imposition ne se dégrade pas (règle d'acceptation, `main` contre candidat)

| couche, grille par défaut | avant | après | delta |
|---|---:|---:|---:|
| basse | 0,864 | 0,867 | +0,003 |
| comping | 1,650 | 1,651 | +0,001 |
| batterie | 1,142 | 1,128 | −0,014 |
| mise en place, tempo, swing | 0,831 | 0,846 | +0,016 |
| harmonie | 1,270 | 1,270 | 0,000 |
| **moyenne** | 1,151 | 1,152 | +0,001 |

Grille utilisateur (training, 8 mesures) : basse 0,864 → 0,864 ; comping 1,623 → 1,618 ; batterie 1,150 → 1,136 ; mise en place 0,837 → 0,855 ; moyenne 1,118 → 1,118. **`make style-check … L3_SEEDS=64 L3_BARS=176` PASSE** (tous les deltas ≤ 0,02 ; références du labo `330c87d`, remesurées avec la grosse caisse GM 35).

**À 16 graines × 48 mesures (les défauts), la commande ÉCHOUE, par bruit d'échantillonnage** : deltas +0,089 (batterie), +0,070 (mise en place) et +0,080 (mise en place, grille utilisateur). Les classes de tempo de chaque graine sont pourtant les mêmes qu'avant (poids et plages inchangés) : seuls le tempo dans la plage, le kit et l'arc sont retirés. Preuve (séquence mesurée avant la remesure GM 35 des références ; l'ordre de grandeur n'en dépend pas) : sur le même profil, le delta de batterie vaut +0,087 à 16 graines, +0,137 à 48, **+0,021 à 128** ; basse +0,037 / +0,076 / +0,027 ; mise en place +0,079 / +0,048 / +0,024. De plus 48 mesures = le seul chorus d'exposition d'un air de quatre chorus (le banc voit deux temps et des balais dans la moitié des graines) : défaut de la mesure, pas du profil. J'ai donc ajouté à `make style-check` (labo, `Makefile`) `L3_SEEDS` et `L3_BARS` (défauts inchangés 16 et 48) et pris 64 × 176 ; **à confirmer par l'orchestrateur** (message envoyé).

### Mélodie E12 et grille utilisateur

- **Mélodie : identique.** `cells.toml` et `profile.toml` ne sont pas touchés ; les notes de la piste `Melody` de 16 graines × 176 mesures sont **identiques, note pour note**, entre `main` et le candidat (distance au corpus 0,3215 des deux côtés, par famille : accord 0,486, intervalles 0,184, phrasé 0,599, registre 0,236, rythme 0,192). Test `la_melodie_swing_joue_dans_l_accord…` vert.
- **Sous grille d'hôte** : test `sous_une_grille_de_huit_mesures_la_graine_habille_et_la_grille_ne_bouge_pas` vert ; L3 en grille utilisateur : deltas ≤ 0,019 (tableau ci-dessus) ; la grille de l'hôte ne bouge pas, la tonalité de l'hôte gagne.

## L4 (juge)

Aucune cible du juge pour `wjazzd_swing` (ni profil ni sous-styles) : pas de L4 exécuté. Une seule étiquette Discogs (`Jazz---Swing`) désigne le swing ; rien ne sépare des classes de tempo : un juge n'y apporterait pas de conclusion.

## Lignes iReal pour training (`t1-usage-training.md` § 2 et § 4.2, à remplacer)

| Style iReal | Profil | Couv. | Plage (BPM) | Remarque |
|---|---|:-:|---|---|
| Slow Swing | `wjazzd_swing` (`sous_style` = `slow`) | ✓ | 100–118 (graine) | balais en majorité, deux temps à l'exposition ; sous 88 BPM, `wjazzd_ballad` ; l'hôte garde `SetBpm` |
| Medium Swing | `wjazzd_swing` (`sous_style` = `medium`) | ✓ | 122–142 | baguettes (balais 1 sur 7), exposition à deux temps ou marche |
| Medium Up Swing, Medium Up Swing 2 | `wjazzd_swing` (`sous_style` = `medium_up`) | ✓ | 148–186 | baguettes ; pas de « 2 » distinct |
| Up Tempo Swing, Up Tempo Swing 2, Double Time Swing | `wjazzd_swing` (`sous_style` = `up_tempo`) | ✓ | 192–265 | arc `rapide` (comping d'une ou deux attaques) |
| Swing Two/Four | `wjazzd_swing` (`sous_style` = `medium`) | ~ | 122–142 | feel par section non reproduit ; deux temps seulement aux chorus d'exposition et de retombée |

§ 4.2, cas `wjazzd_swing` : remplacer « choisir une graine dont `rythme` est… » par : lire `StyleProfile.session.exposed` (`sous_style`), proposer ses variantes, imposer `ForceSessionVariantNamed { group: "sous_style", name }` **depuis la mesure 1** (non changeable à chaud), puis `SetBpm`. Seuils iReal → sous-style : < 100 `slow` (ou `wjazzd_ballad` sous 88), 100-139 `medium`, 140-219 `medium_up`, ≥ 220 `up_tempo` ; `SetBpm` gagne sur la plage de la variante, le kit et l'arc restent ceux du sous-style. Ne pas imposer `SetSwing`.

## Écoute pour William (liens non ouverts)

`harmonium://open?profile=<worktree>/profiles/wjazzd_swing&seed=<n>&variant=sous_style:<nom>` avec `<worktree>` = `/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-swing/harmonium` : `slow` graine 8 (100 BPM, balais, orgue) ; `medium` graine 3 (130 BPM, guitare, exposition à deux temps) ; `medium_up` graine 3 (168 BPM, marche dès le chorus 1) ; `up_tempo` graine 3 (260 BPM, arc `rapide`).

## Grosse caisse : « plume » inchangée, à trancher à l'écoute

Depuis le correctif de mesure GM 35 / tom 41 (`references/styles/correctif-batterie-gm.md`), les cibles de grosse caisse du swing montent : coups par mesure, par classe de tempo et par source (pièces ≥ 2) : `slow` 0,68 (RWC) à 3,47 (GMD, 2 pièces), Groove2Groove 2,24, LMD 1,79 ; `medium` 0,66 (RWC) à 2,48 (GMD), Groove2Groove 1,08 ; `medium_up` 0,21 (RWC) à 2,55 (LMD), Groove2Groove 1,39 ; `up_tempo` 0,35 (McKenzie, 3 pièces) à 1,99 (LMD), Groove2Groove 1,25. Le moteur joue 0,13-0,38 par mesure (grosse caisse « plume » des balais et des baguettes jazz, choix de métier A6) : **je n'y touche pas** (hors périmètre, décision donnée). L'écart de batterie des tableaux ci-dessus la contient déjà ; si William la veut plus présente à l'écoute, c'est un réglage du profil (`drums`), pas des sous-styles.

## Limites

- Les sous-styles diffèrent surtout par le tempo, le swing, le kit et l'arc ; les références de basse, de comping et de batterie ne se distinguent pas par classe (sources séquencées, JTD sans comping séparé, WJazzD sans attaques).
- Classes extrêmes à peu de pièces par source (up_tempo : McKenzie 3, LMD 2 ; slow : GMD 2, RWC 2).
- Pas de feel par section, pas de `two_feel` (voir plus haut). L'harmonie n'est pas touchée (écart 0,98 inchangé).
