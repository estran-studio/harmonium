# P3 — Mambo de `gmd_afrocuban` (boucle d'évaluation de la phase 021)

> **Note R2 (`r2-reprises-batterie.md`).** Le kit du mambo est remesuré avec la grosse caisse GM 35 (G2G 0,00 → 1,36 par mesure ; `TUNING_VERSION` 46) ; « sans grosse caisse » ci-dessous est l'ancienne mesure.

**Statut** : branche `feat/021-mambo` (base `main` `512b0ac`), `TUNING_VERSION` 39. **Écoute de William en attente** (rien n'a été joué). Boucle : [`boucle-evaluation.md`](boucle-evaluation.md) ;
labo : branche `wquintal/021-p3-mambo` (non poussée), `afrocuban-sous-styles.md` § 9. Données écrites par [`p1/construire.py`](p1/construire.py).

## 1. La référence d'abord (labo)

Trois défauts, corrigés **avant** de toucher le profil (détail : labo, `references/styles/afrocuban-sous-styles.md` § 9) :

| défaut | avant | après |
|---|---|---|
| titres de variété classés « mambo » (Lou Bega ×5, Shaft, Paparizou, « mambo house », artiste « Mambo Chillum ») | 59 pièces : G2G 32, archives 19, LMD 6, LMD clean 2 | 50 : G2G 32, archives 17, LMD clean 1 ; **LMD (six pièces de variété) n'est plus une source** |
| tempo des styles Band-in-a-Box à clave d'une mesure non converti (`L_MAMBOJ` 90, `L_TITO` 115) | G2G p10 / p50 / p90 : 92 / 160 / 232 | 122 / 182 / 235 (bimodal : 120–145 et 175–235 ; archives 105 / 120 / 176) |
| accords de G2G **inférés** (la basse joue la fondamentale de la grille ABC dans 226 mesures sur 226 ; l'inférence : 60 %) | basse, degrés au premier temps : « fondamentale 12 % » pour tous les styles G2G | 100 % ; distance de la basse du mambo à G2G 1,10 → 0,71 (moteur inchangé) |

## 2. Diagnostic (moteur `main`, références corrigées)

L3 (`make styles-distance`) : mambo → sa référence 1,61 (basse 1,22, comping 1,52, batterie 2,24, mise en place 1,45) ; → celle du `son` 1,47. Par source (G2G / archives) : basse 0,71 / 1,72,
comping 1,48 / 1,56, batterie 2,04 / 2,44, mise en place 1,13 / 1,78. L4 (juge) : P(Latin---Mambo) 0,14 %, rang 166, références au rang 100/400 : **non concluant**.
Écarts d'accord des deux sources (les seuls qui valent d'être corrigés) : basse étroite (étendue 10 demi-tons contre 17 et 24) et à vélocités plates (écart type 7 contre 15 et 20) ;
comping deux fois moins dense (4,6 attaques par mesure contre 7,8 et 9,4) ; kit : LMD (variété) dans la médiane des sources ; couche latine à −10 dB du mix contre −3,7 dB dans G2G.

## 3. Changements (un commit par étape)

1. **Kit** tiré de la référence corrigée (G2G + archives) : batterie 2,24 → 2,04.
2. **Basse** : fondamentale à l'octave grave sur trois gabarits (étendue 10 → 17 demi-tons), accents `BASS_ACCENT` (écart type 7 → 12) : 1,22 → 0,97. **Comping** : motifs de G2G plus denses : 1,52 → 1,33.
3. **Percussion** : maracas en croches et timbale (pas 10 et 14, 0,65) dès `medium` (G2G les joue en continu ; une exposition de 32 mesures n'entendait que conga, cloche, güiro).
4. `TUNING_VERSION` 39, `profile_d2_main.json` (seule l'étiquette change).

**Essayé et écarté** (la règle d'acceptation a joué) : durées du comping allongées (comping 1,52 → 1,63) ; voicing du comping figé (serre 1,62, shell 1,58, triade fixe 1,80 contre 1,52) ; accents de vélocité du comping (−0,01 seulement) ;
**niveau de la couche latine à la vélocité de G2G** (couche à −4,4 dB du mix comme G2G, mix natif −17 à −20 LUFS, crête ≤ −0,7 dBFS) : P(cible) du juge 0,22 % → 0,09 % ; le niveau de 019 est donc conservé (**écart documenté** : la couche latine reste 6 dB sous G2G ; à trancher à l'écoute). Tempo non élargi (le mode vif s'arrête à 200 ; G2G monte à 235).

## 4. Avant / après

L3, `make style-check PROFILE=gmd_afrocuban ALL_EXPOSED=1` contre `main` (références corrigées des deux côtés) : **PASSE**. Mambo, grille par défaut :

| | basse | comping | batterie | mise en place | moyenne |
|---|---|---|---|---|---|
| mambo → sa référence, avant | 1,22 | 1,52 | 2,24 | 1,45 | 1,61 |
| mambo → sa référence, après | **0,97** | **1,33** | **2,04** | 1,46 | **1,45** |
| mambo → référence du `son`, après | 0,64 | 1,15 | 1,95 | 1,50 | 1,31 |
| mambo → G2G seul (sa référence), avant → après | 0,71 → 0,46 | 1,48 → 1,13 | 2,04 → 1,81 | 1,13 → 1,13 | 1,34 → 1,13 |
| mambo → archives seules, avant → après | 1,72 → 1,48 | 1,56 → 1,52 | 2,44 → 2,27 | 1,78 → 1,78 | 1,88 → 1,76 |

**Critère « plus proche de sa référence que de celle du `son` » : ✗ sur la référence complète (1,45 contre 1,31), ✓ sur la source commune Groove2Groove (1,13 contre 1,31).** Les archives MIDI d'amateurs (vélocités saturées, kit de variété, 6,7 notes de basse par mesure), seule source
que le `son` n'a pas, pèsent la moitié de la distance du mambo ; les deux sources s'accordent encore sur des écarts structurels (comping à quatre notes plaquées contre 1 à 3 notes : tierce et septième, voicing ; micro-timing du comping −14 ms commun à tout le profil ; vélocités de kit) hors du périmètre des données du sous-style.
`son`, `cha_cha`, `bolero`, `songo` : delta L3 0,000 partout ; MIDI identiques (4 sous-styles × 16 graines × 32 mesures, 9 autres profils × 3 graines, profil sans imposition).

L4, P(cible) moyenne (16 graines × 32 mesures) : mambo 0,14 % → 0,22 %, **non concluant** (références au rang 100/400) ; son 6,7 %, cha_cha 10,7 %, bolero 0,4 %, songo 2,8 % inchangés. La probabilité de la famille (cible + proches) du mambo baisse
(4,4 % → 1,0 %, 16 graines, intervalle large) : non concluant, noté.

## 5. À écouter (William)

`harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-mambo/harmonium/profiles/gmd_afrocuban&seed=13` (puis, dans le REPL, `variant sous_style mambo`) ; graines 13, 19, 20 (mode lent), 1 à 3 (mode vif).
À écouter : basse plus grave et plus accentuée, comping plus dense, maracas et timbale dès l'exposition, **niveau de la couche latine** (à −10 dB du mix : faut-il le remonter ?).

## 6. Reproduire

`python3 specs/021-sous-styles/p1/construire.py --refs <labo>/references/styles` (idempotent ; refs du labo `wquintal/021-p3-mambo`) ;
`make style-check PROFILE=gmd_afrocuban ALL_EXPOSED=1 ENGINE_DIR=<ce worktree> ENGINE_BIN=<ce worktree>/target/release/harmonium-cli PROFILES_DIR=<ce worktree>/profiles` depuis un worktree du labo rebasé sur `main`.
