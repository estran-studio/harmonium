# P2 — Percussions latines du `son` et du `songo`

> **Note R2 (`r2-reprises-batterie.md`).** « Le `son` de G2G n'a presque pas de kit » reste vrai pour Groove2Groove (0,57 coup par mesure) mais pas pour LMD salsa (2,74), LMD clean (3,56) et les archives (1,21), que la mesure d'origine sous-estimait ; `KIT_DELTA["son"] = -18` est gardé tel quel, à réécouter.

**Statut** : livrée sur `feat/021-percu-latines` (base `main` `34cd3a6`), `TUNING_VERSION` 38. **Écoute de William en attente** : rien n'a été joué ;
tout est mesuré hors ligne, en fichiers. Plan : [`plan.md`](plan.md) ; profil : `profiles/gmd_afrocuban/README.md` ; mesure :
[`p2/mesurer.py`](p2/mesurer.py) ; données écrites par [`p1/construire.py`](p1/construire.py) (réécrit les 36 patterns du `son`, ajoute les figures du `songo`).

## Diagnostic (avant)

Mesures : 16 graines × 32 mesures, MIDI du moteur (`--force-variant sous_style=…`) contre les références du juge L4 (Groove2Groove, mêmes programmes et
contrôleurs), `p2/mesurer.py`. Niveau = RMS de la couche seule, rendu du juge (`fluidsynth`, 16 kHz), relatif au mix.

| | `son` moteur | `son` G2G | `songo` moteur | `songo` G2G |
|---|---|---|---|---|
| Vélocité moyenne du canal 9 | 46 | 88 | 41 | 72 |
| Couche latine, niveau re mix | **−9,3 dB** | −4,0 dB | **−13,5 dB** | −4,9 dB |
| Kit, niveau re mix | −7,9 dB | −10,4 dB | −5,6 dB | −5,7 dB |
| Conga, pas joués | 0 (1,0), 4, 12 (0,49), 6, 8 (0,97), 14 (0,95) : tumbao de **basse** | 4, 12 (0,97), 14 (0,67) | pas pairs ×16 + grave 0 et 8 en double | 2, 4, 8, 10, 12, 14 (0,5 à 0,93) |
| Cloche | cloche de ride (touche 53) 2,4/mesure aux pas 0, 4, 6, 8, 12, 14, vélocité 50 ; **aucun cowbell** | cowbell 0 et 8 (0,88), vélocité 99 | cowbell 0, 8 ; B déplace 8 → 10 (0,00 mesuré) | 0, 8 (0,38), 6, 14 (0,33) |
| Güiro, bongo | absents au corps (sommet seulement) | güiro `x...x.x.x...x.x.` 96 %, bongo martillo 33 % | güiro seul | + shaker 90 %, bongo `x.x...x.........` |
| Shaker | croches, vélocité 32 (non mesuré) | aucun | aucun | croches 90 % |

Constats : (1) la **couche latine est 5 à 9 dB trop basse** (vélocités de 019 ≈ moitié de celles de G2G ; le mixage de 019 est réglé sur le LUFS natif) ;
(2) le **tumbao de conga est celui de la basse** (grave sur 1 et 3, ouverte sur 6 et 14) : seul le pas 14 est commun avec G2G et IEMP (4, 12, 14) ;
(3) la **cloche est un timbre de cymbale** (53), pas un cowbell (56), absente de la couche « latine » du juge ; (4) les figures ne sont **pas trop variées** :
elles sont plus rigides que G2G (la conga du `songo` à 95 % contre 33 %) — l'hypothèse « figures non tenues » est **fausse** ; (5) clave : alignée (0,49 aux pas 0, 4, 6, 8, 12) ; (6) le kit
(GMD) joue caisse claire et cross-stick fantômes (3,3 par mesure) là où G2G n'en a presque pas.

Sensibilité du juge (coupure ou échelle d'une famille sur les MIDI à niveau G2G, 8 graines, `son` P = 4,8 %) : sans conga 0,7 %, sans güiro 1,5 %, sans claves 2,6 %,
sans cloche 4,5 %, sans bongo 5,4 %, sans shaker 5,9 % ; couche latine ×0,85 : 2,6 %, ×0,7 : 0,8 % ; kit ×0,5 : 6,9 %, sans kit : 8,2 %. `songo` : sans conga 1,2 % (P = 2,8 %), kit ×0,5 : 4,8 %.

## Changements

Une étape = un commit : `feat(021/P2) : figures …`, puis `niveau …`, puis `TUNING 38`.

1. **Figures** (G2G, IEMP) : `son` — conga aux pas 4, 12, 14 (+ 2 et 10 à 0,75 au corps : IEMP .61 à .88), cloche = cowbell sur 0 et 8 dès l'exposition, güiro
   `x...x.x.x...x.x.` et bongo martillo `x.x...x.x.x.....` au corps, shaker retiré, cloche de ride de 019 retirée ; `songo` — conga 2, 4, 8, 10, 12, 14 sans doublon, cloche B = A + 6 et 14,
   shaker au corps, bongo et maracas selon G2G. Règles de métier restantes : voix des congas (sourde 4 et 12, ouverte 2, 10, 14), cloche de sommet, timbales, maracas du `son`.
2. **Niveau** : vélocités moyennes de G2G par famille (`VELOCITY_G2G`), ramenées par `LEVEL_SCALE` au budget du mixage natif (à l'échelle 1 le `son` sort à −16,1 LUFS et +4 dBFS de crête vraie, base −18,7 et −0,5) :
   conga 1,0, cloche 0,6, bongo 0,7, güiro 0,85, claves 0,8 ; `songo` à l'échelle 1. Kit baissé sous la couche latine (`KIT_DELTA` : `son` −18, `songo` −8) — choix dicté par le juge (sensibilité ci-dessus) et par la mesure du kit de G2G.
3. `TUNING_VERSION` 38 ; `profile_d2_main.json` : seule l'étiquette change ; les neuf autres profils et `cha_cha`, `bolero`, `mambo` : MIDI identique octet pour octet (16 graines × 32 mesures).

## Après : niveaux et mixage natif

| | `son` avant → après | `songo` avant → après |
|---|---|---|
| Couche latine re mix (juge) | −9,3 → **−4,0** (G2G −4,0) | −13,5 → **−4,1** (G2G −4,9) |
| Kit re mix (juge) | −7,9 → −14,7 | −5,6 → −9,1 |
| Mix natif (LUFS, graines 1 et 2) | −18,7 / −19,5 → −17,4 / −17,9 | −19,9 / −21,2 → −18,5 / −19,2 |
| Crête vraie (dBFS) | −0,5 / −2,6 → −0,5 / **+0,3** | −4,6 / −5,6 → −1,0 / −3,2 |

La crête du `son` (seed 2) dépasse 0 dBFS de 0,3 dB (base −2,6) : attaques de cloche, claves, güiro et bongo simultanées sur les temps 1 et 3. **Écart documenté** : à tenir à l'écoute (baisser claves ou cloche d'un cran dans `LEVEL_SCALE`).

## Juge L4 (`make judge`, MAEST, 16 graines × 32 mesures ; cache du labo, références inchangées)

| sous-style | | P(cible) | rang médian /400 | P(famille) | ratio calibré | verdict | Δ logit coupe des latines (moteur / réf.) |
|---|---|---:|---:|---:|---:|---|---|
| `son` | avant | 0,08 % | 248 | 2,1 % | 0,005 | échoue | −0,53 / −3,29 |
| `son` | **après** | **6,74 %** | **26** | 16,1 % | **0,381** | **limite** | **−4,63** / −3,29 |
| `songo` | avant | 0,51 % | 102 | 5,9 % | 0,122 | échoue | −0,28 / −1,91 |
| `songo` | **après** | **2,79 %** | **38** | 9,1 % | **0,669** | **limite** | **−2,03** / −1,91 |
| `cha_cha`, `bolero`, `mambo` | identiques (MIDI identique) | 10,75 % / 0,37 % / 0,14 % | 20 / 156 / 166 | | 18,18 / 3,81 / 1,64 | non concluant | |

Essais intermédiaires (même chaîne) : niveau G2G plein, kit intact : `son` 7,49 % (ratio 0,42, crête +4 dBFS) ; échelle 0,7 sur toute la couche : 1,6 % (0,09) ; `songo` kit −12 : 3,17 % (0,76, « passe »), retenu −8 pour la distance L3 (ci-dessous).
La coupe des percussions latines fait désormais chuter le logit du moteur de 4,6 (références 3,3) : la couche pèse comme dans les références. Le `songo` atteint 0,67 de la barre ; le `son`, 0,38 (seuil « passe » 0,75 non atteint, **écart documenté** : le moteur ne joue ni voix ni mélodie, la clave et le montuno restent des règles de métier).

## Distance L3 (`make styles-distance`, 16 graines × 48 mesures, grille par défaut)

| généré → sa référence | basse | comping | batterie | mise en place | moyenne |
|---|---|---|---|---|---|
| `son` avant → après | 1,20 → 1,20 | 1,54 → 1,54 | **2,60 → 2,56** | 1,45 → 1,45 | 1,70 → 1,68 |
| `songo` avant → après | 1,18 → 1,18 | 1,32 → 1,32 | 2,01 → 2,06 | 1,13 → 1,13 | 1,41 → 1,42 |
| `cha_cha`, `bolero`, `mambo`, défaut | inchangés | inchangés | inchangés | inchangés | 1,35 / 1,52 / 1,75 / 1,53 (défaut, avant 1,54) |

La batterie du `son` se rapproche (la cloche de ride, 3,25 coups par mesure contre 0 dans G2G, disparaît) ; **celle du `songo` ne se rapproche pas** (+0,05, limite de la tolérance) : la couche « batterie » de L3 ne mesure
que les voix du kit GMD, dont les vélocités (38 à 54 dans le moteur, 55 à 97 dans le GMD et G2G) restent plafonnées à 4,0 : baisser le kit les éloigne encore, ce que le juge récompense. Conflit L3/L4 tranché pour L4 (kit −8, non −12).
Les percussions latines hors rôles du GMD (conga, cloche, güiro…) ne sont pas dans L3 (`percussion_not_measured`).

## Pour l'écoute de William (à ouvrir par William)

`harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-percu-latines/harmonium/profiles/gmd_afrocuban&seed=<n>` puis, dans le REPL du studio, `variant sous_style son` ou `variant sous_style songo`
(graines : `son` 2, 4, 6 ; `songo` 1, 7, 17, tirage libre). À écouter : conga (4, 12, 14), cloche sur 1 et 3, niveau relatif au kit et au comping, crête du `son`.

## Limites et décisions sans William

- Le niveau relatif à G2G est un **modèle d'éditeur** (Band-in-a-Box) : la vélocité n'est pas celle d'un enregistrement ; IEMP (humain) ne donne que des crêtes par instrument (conga et cloche ≈ −5 dB de la basse), cohérent avec ≈ −4 dB mesuré ici.
- `LEVEL_SCALE` et `KIT_DELTA` sont des réglages (mixage natif, sensibilité du juge), pas des mesures de corpus ; le kit baisse sans que L3 le demande.
- Classifieur : le juge est une cible, non une vérité ; l'écoute décide.
- Reproduire : `python3 specs/021-sous-styles/p1/construire.py --refs <labo>/references/styles` (idempotent) ; labo : `~/orca/workspaces/harmonium_lab/p2-mesure` (branche `wquintal/021-p2-mesure`) ; `ENGINE_DIR=<ce worktree>`.
