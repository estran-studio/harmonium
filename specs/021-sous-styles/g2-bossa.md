# G2 — Profil `gmd_latin_brazilian_bossa` : sous-styles et grilles (phase 021)

**Statut** : livré sur la branche `feat/021-bossa` (moteur, `TUNING_VERSION` 43) et `wquintal/021-g2-bossa` (labo). Reprise après un arrêt par limite de débit : le labo a été rebasé sur `main` (`330c87d`, références remesurées avec la grosse caisse GM 35 et le tom GM 41), les mesures de batterie refaites, `make style-check` rejoué à 64 graines × 80 mesures.
**Rien n'a été écouté** (aucun studio, aucun son) : William écoute avant de déclarer le style fini (liens plus bas).
Tout ce qui est « mesuré » vient d'une exécution de cette tâche sur la banque du labo.

## Ce qui est livré

| Où | Quoi |
|---|---|
| `profiles/gmd_latin_brazilian_bossa/` | `profile.toml`, `session.toml`, `percussion.toml`, `arc.toml` : **deux sous-styles** `bossa` et `slow_bossa` (groupe exposé `sous_style`), basse, comping, batterie, harmonie étiquetés par sous-style ; `README.md` |
| `specs/021-sous-styles/g2/construire.py` | générateur des blocs `# g2:début … # g2:fin` et de `session.toml` à partir des JSON du labo (`--refs <labo>/references/styles`) ; rejoué sur le labo remesuré : **aucune différence** |
| `harmonium_core/tests/gmd_latin_brazilian_bossa_sous_styles_tests.rs` | 9 tests de contrat des sous-styles ; `gmd_latin_brazilian_bossa_profile_tests.rs` (12 tests) impose `sous_style=bossa` |
| `harmonium_core/src/tuning.rs` | `TUNING_VERSION` 43 ; `harmonium_cli/tests/fixtures/profile_d2_main.json` régénéré (champ `source`) |
| Labo `src/harmonium_lab/styles/bossa_build.py`, `make bossa-measures` | règle de classement par pièce, `references/styles/bossa_{medium,slow}.json`, `bossa-classification.jsonl`, `bossa-sous-styles.json`, `harmonie/bossa_{medium,slow}.json`, `bossa-sous-styles.md` ; test `tests/test_bossa_build.py` |
| Labo, `Makefile` | `L3_SEEDS` et `L3_BARS` repris de G3 (cherry-pick `0d647fe`) |

## Sous-styles : règle de classement et décisions

| Sous-style | Pièces (G2G / GuitarSet / LMD / PDMX / RWC / McKenzie / WJazzD) | Tempo du profil | Règle |
|---|---|---|---|
| `bossa` | 112 / 36 / 7 / 5 / 3 / 1 / 22 | 122–132 (2), 134–150 (2), 152–180 (1) | tout ce qui n'est pas lent |
| `slow_bossa` | 36 / — / 4 / 1 / — / 1 / 1 | 90–112 (3), 80–90 (1) | style d'éditeur Band-in-a-Box « slow » ou tempo nominal ≤ 112 BPM ; autres sources : tempo ≤ 112 |
| `bossa_electrique` | **non créé** | | aucune source n'étiquette l'électrique ; test de séparation G2G : piano électrique contre le reste 0,060 pour 0,044 en moyenne et 0,055 au plus sur 12 découpes au hasard (bruit) ; le timbre reste le groupe de session `comping` (`piano_electrique`, `acier`) |

Poids de tirage `bossa` 3 contre `slow_bossa` 1 (parts de pièces 112 contre 36). Le groupe `sous_style` est exposé à l'hôte ; `tempo`, `kit`, `énergie` et `arc` en dépendent par `when`. Comme `gmd_afrocuban` et `gmd_country`, `sous_style` ne se change pas à chaud (il règle le tempo) : `ForceSessionVariantNamed` depuis la mesure 1.

| Couche | `bossa` | `slow_bossa` | Statut |
|---|---|---|---|
| Basse | 9 gabarits de 019 + 2 motifs de G2G (`x.....x.x.......`, `x.......x.......`, tous attaquent le pas 8) ; `x.....x.x.....x.` 41 % ; le un joué 93 % | 7 gabarits de G2G ; `x.....x.x.....x.` 34 % ; la basse saute le un dans 28 % des mesures | **mesuré** (G2G) |
| Comping | 12 motifs de 019 + 9 (G2G, GuitarSet) | 9 motifs de G2G, étiquettes `slow_bossa_*` | **mesuré** ; phrases : métier |
| Batterie | 9 patterns du GMD + 6 de la banque (G2G 2, LMD 1, PDMX 1) | 6 patterns (G2G 2, LMD 1), ride 57 % | **mesuré** ; seuils par densité : service |
| Grilles | 7 boucles de 16 mesures (5 majeures, 2 mineures) | 4 boucles de 16 mesures (3 majeures, 1 mineure), **un changement d'accord par mesure au plus** | **règles de métier** (aucune source ne donne forme ni durée d'accord) ; cibles mesurées |

Grilles de `bossa` (poids) : `maj_tourne_cadences` 14, `maj_dominantes_secondaires` 12, `maj_cycle_des_quintes` 10, `maj_diminues_et_triton` 10, `maj_i7_iv_mineur` 8, `min_tourne` 18, `min_cadences` 14 (mineur 37 % : un chorus tire sa boucle seul et la pièce de 48 mesures est lue mineure si la plupart de ses chorus le sont). `slow_bossa` : `maj_lente_tourne` 12, `maj_lente_iv_mineur` 10, `maj_lente_cadences` 8, `min_lente` 12. Écriture : degré + qualité (`maj7`, `m7`, `7`, `m7b5`, `7b9`, `dim7`, `m6`), `:0.5` = une blanche ; I–VIm–IIm–V, cadences II–V à la blanche, dominantes secondaires, I7 → IV, IV mineur, diminué de passage, substitution de triton, cycle des quintes ; aucune œuvre reproduite ni nommée (D4). **Une grille de 16 mesures par chorus**, tirée dans la banque du sous-style (019 : cinq boucles de 4 mesures répétées, 1,0 changement par mesure, 3,5 accords distincts). La grille fournie par l'utilisateur reste prioritaire.

## Batterie : correction GM 35 / 41 (reprise)

Avant le correctif, la grosse caisse (GM 35) et le tom (GM 41) des sources GM n'étaient pas reconnus : G2G donnait 0,61 grosse caisse par mesure ; après, **2,90** (médium 2,93, lent 2,87), motif `x.....x.x.....x.` (pas 0, 6, 8, 14 ; probabilités 0,79 / 0,57 / 0,79 / 0,58). LMD 3,13 / 3,71, PDMX 3,06, RWC 3,30, GMD 6,15 (kick du batteur).

- `bossa_build.py` rejoué sur le labo rebasé : `bossa_medium.json`, `bossa_slow.json` et `harmonie/` **identiques** (les références de G2 avaient déjà été produites avec `drum_role` corrigé) ; `construire.py` rejoué : **le profil ne change pas**. Les patterns de batterie portent donc déjà la grosse caisse mesurée : `pas 0 et 8` à 60 % des mesures, `6` ou `14`, `delta_velocity` −20 hors temps ; aucune décision n'a été prise sur une grosse caisse « rare ».
- Contrôle sur le moteur généré (`bossa`, 64 graines × 80 mesures) : coups de grosse caisse par mesure **3,25** (G2G 2,93, LMD 3,13, PDMX 3,06, écart 0,19 fois l'écart typique entre styles) ; probabilité par pas de la grosse caisse : écart 0,45 ; slow : 2,67 contre 2,87 (écart 0,55).
- **Écarts restants de la batterie** (distance 1,81 pour `bossa`, 1,63 pour `slow_bossa`, dominée par la famille « répétition », 3,1 à 3,9) : (a) répétition du couple grosse caisse / caisse claire d'une mesure à la suivante, retards 1, 2, 4, 8 : cible G2G 0,33 / 0,63 / 0,61 / 0,61, généré 0,01 (les coups sont tirés par pas, les sources jouent des motifs figés) ; (b) mesures couvertes par les couples de la banque 0,02 contre 0,64 ; (c) vélocité moyenne de la grosse caisse 41,7 contre 59,3 (G2G), 89 (LMD), 78 (PDMX) : la voix `kick` est à 47, **niveau de mixage calé en solo** sur le LUFS, non repris des sources (les sources GM n'avaient aucune vélocité de grosse caisse avant le correctif). (a) demanderait des motifs de batterie à plusieurs mesures tirés par phrase (comme les phrases alignées sur la clave de `gmd_afrocuban`) : **non fait**, à décider ; (c) se règle à l'écoute.

## Correction après le premier passage de la CI

`cargo test --workspace` (local et CI) échouait sur `la_basse_arrive_sur_la_basse_publiee_a_chaque_changement_dans_la_fenetre_du_profil` (graine 17, mesure 59, pas 8) : le gabarit de basse `x...............` ajouté à `bossa` (G2G 5,6 %) n'attaque pas le pas 8, un changement d'accord à la blanche restait sans basse. Il est remplacé par `x.......x.......` (G2G 10 %, attaque le pas 8) ; `slow_bossa` a trois gabarits sans attaque au pas 8 (motifs de G2G) : sa grille `maj_lente_cadences` perd son changement à la blanche (une mesure II–V devient deux mesures), aucune grille du lent ne change d'accord à la blanche (test `les_grilles_du_sous_style_lent_ne_changent_d_accord_qu_a_la_mesure`). Une grille d'utilisateur à la blanche sous `slow_bossa` peut rester sans basse sur ce changement (limite du profil, dans son README).

## Distance générée ↔ banque (`make style-check`)

Candidat `HEAD` de `feat/021-bossa` (TUNING 43) contre `main` du moteur `0d52986` (TUNING 41). **PASSE** aux deux tailles d'échantillon ; lignes `bossa_medium` et `bossa_slow` « sans base » (la base n'a pas le groupe `sous_style` : `--force-variant` échoue ; non bloquant). L4 : P(cible) 0,9 % contre 1,1 % [0,8 ; 1,5] (« limite → limite », passe).

**64 graines × 80 mesures** (cinq chorus de 16 mesures : un air complet), commande : `make style-check PROFILE=gmd_latin_brazilian_bossa ALL_EXPOSED=1 ENGINE_DIR=… ENGINE_BIN=… BASE_ENGINE_DIR=… BASE_ENGINE_BIN=… L3_SEEDS=64 L3_BARS=80`.

| Grille | Couche | avant | après | delta |
|---|---|---:|---:|---:|
| défaut | basse | 0,898 | 0,876 | −0,022 |
| défaut | comping | 1,042 | 0,958 | −0,084 |
| défaut | batterie | 1,993 | 1,809 | −0,184 |
| défaut | mise en place, tempo, swing | 0,781 | 0,479 | −0,302 |
| défaut | **harmonie** | 2,050 | 1,232 | **−0,818** |
| défaut | moyenne | 1,353 | 1,071 | −0,282 |
| utilisateur | basse | 0,862 | 0,858 | −0,005 |
| utilisateur | comping | 0,969 | 0,947 | −0,023 |
| utilisateur | batterie | 2,005 | 1,812 | −0,192 |
| utilisateur | mise en place | 0,793 | 0,482 | −0,311 |
| utilisateur | moyenne | 1,157 | 1,025 | −0,133 |

**16 graines × 48 mesures** (défaut de la cible ; *à qualifier* : ±0,08 par couche à loi identique, 48 mesures ne couvrent que le premier chorus) : basse 0,923 → 0,908 (−0,015), comping 1,046 → 1,018 (−0,028), batterie 2,007 → 1,778 (−0,230), mise en place 0,787 → 0,472 (−0,315), harmonie 1,960 → 1,229 (−0,731), moyenne 1,345 → 1,081 ; grille utilisateur : basse −0,065, comping −0,011, batterie −0,227, mise en place −0,316. Aucune couche n'augmente aux deux tailles ; la seule couche dont le delta dépasse le bruit est l'harmonie.

### Matrice des sous-styles (64 × 80, distance moyenne des couches ; plus bas = mieux)

| généré \ référence | `bossa` | `slow_bossa` |
|---|---|---|
| `bossa` | **1,06** | 1,40 |
| `slow_bossa` | 1,33 | **1,30** |
| défaut (sans variante) | **1,05** | 1,35 |

Chaque sous-style est plus proche de sa référence que de l'autre, **de peu pour `slow_bossa`** (1,30 contre 1,33). Par couche, `bossa` : basse 0,92 / 1,13, comping 0,91 / 1,20, batterie 1,85 / 1,78 (la seule qui préfère l'autre référence), mise en place 0,41 / 1,19, harmonie 1,22 / 1,68. `slow_bossa` : mise en place **0,63 / 1,30**, batterie 1,63 / 1,81 ; mais basse 1,17 / 1,15, comping 1,36 / 1,02 et harmonie 1,68 / 1,37 préfèrent la référence de `bossa`. Lecture : les références ne reposent pas sur les mêmes sources (le comping de `bossa` a GuitarSet « assez » et RWC, celui de `slow_bossa` seulement G2G et LMD, 4 pièces), les distances par couche ne se comparent pas rigoureusement d'une colonne à l'autre ; la référence d'harmonie du lent (LMD, 4 pièces aux accords inférés, 1,58 changement par mesure contre 0,89 généré) est une indication, pas une cible.

### Harmonie L3 (`bossa`, grille par défaut)

| Mesure | généré | LMD | RWC |
|---|---:|---:|---:|
| changements d'accord par mesure (médiane) | 1,09 | 1,32 | 1,22 |
| accords distincts sur 16 mesures | 8,6 | 7,7 | 8,0 |
| fenêtres de 8 mesures sur ≤ 2 accords | 0,00 | 0,08 | 0,02 |
| dominantes / dominantes secondaires | 0,33 / 0,09 | 0,18 / 0,01 | 0,18 / 0,05 |
| pièces en mode mineur | 0,05 | 0,29 | 0,33 |

Écart principal : la durée des accords (la source infère des changements à la blanche : 0,65 de la durée contre 0,21 généré) ; part de pièces mineures lue à 5 % pour un poids de boucles de 37 % (comme `gmd_afrocuban`). 019 : harmonie 2,05, répétition à 16 mesures 1,00.

## Ligne à ajouter à la table iReal (`t1-usage-training.md` § 2)

| Style iReal | Profil | Couv. | Plage (BPM) | Remarque |
|---|---|:-:|---|---|
| Bossa Nova, Bossa Acoustic | `gmd_latin_brazilian_bossa` (`sous_style` = `bossa`) | ✓ | 122–180 | `Bossa Acoustic` : imposer `comping=nylon` |
| Bossa Electric | `gmd_latin_brazilian_bossa` (`sous_style` = `bossa`, `comping=piano_electrique`) | ✓ / ~ | 122–180 | pas de sous-style : le timbre se règle par `ForceSessionVariantNamed` (aucune source n'étiquette l'électrique) |
| Slow Bossa, Bossa Ballad | `gmd_latin_brazilian_bossa` (`sous_style` = `slow_bossa`) | ✓ | 80–112 | remplace « Slow Bossa < 104 : hors plage » de la ligne actuelle ; Bossa Ballad `~` |
| Bossa Cha, Bossa/Swing | `gmd_latin_brazilian_bossa` (`sous_style` = `bossa`) | ~ | 122–180 | feel de section non reproduit |

La plage du profil devient 80–180 (`min_bpm` 80). Remplacer « 104–180 » des lignes 62 et 63 du tableau actuel.

## Écoute (William) — liens, non ouverts

`harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-bossa/harmonium/profiles/gmd_latin_brazilian_bossa&seed=<n>` (graines 1 à 3), puis dans le REPL du studio `variant sous_style bossa` ou `variant sous_style slow_bossa`. À écouter : la **grosse caisse** (pas 0, 6, 8, 14 ; elle sonne à 47, plus douce que les sources), le charleston au corps de l'arc « charleston », le balais du sous-style lent, la **grille de 16 mesures** qui change à chaque chorus.

## Limites

- Groove2Groove : un seul éditeur, synthétique, tempo nominal ; **CC BY-NC 4.0** (agrégats seulement) : décision du propriétaire sur l'usage dans un profil MIT OR Apache-2.0.
- Le lent est mince hors G2G (LMD 4 pièces) ; harmonie et comping du lent à lire comme des indications.
- Batterie : répétition d'une mesure à l'autre et vélocité de la grosse caisse (voir plus haut).
- Durée et forme des accords : règles de métier ; aucun feel ternaire (16 pas).
- Conflits attendus à la fusion avec `feat/021-reggae` (PR #44, `TUNING_VERSION` 45) : `tuning.rs`, `profile_d2_main.json` (à régénérer : `HARMONIUM_UPDATE_GOLDENS=1 cargo test -p harmonium-cli --bin harmonium-cli profile_d2`), `profiles/README.md`.

## Acceptation

Voir le message de rendu de la tâche.
