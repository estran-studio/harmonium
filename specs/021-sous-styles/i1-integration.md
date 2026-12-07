# I1 — Intégration de la phase 021 (sous-styles, corrections Q1/Q2, `gmd_country`)

**Statut** : branche `feat/021-sous-styles` (P1 + M1) fusionnée avec `feat/021-q1-corrections` (Q1 + Q2) et `feat/021-country` (N1), `gmd_country` mis sur le schéma 021, distance du labo rejouée sur l'ensemble. Rien n'est poussé, rien n'est fusionné dans `main`. **Rien n'a été écouté** (aucun studio, aucun son) : l'écoute de William reste le critère de fin de chaque style.

## Ce qui a été fait

1. **Fusions** (`git merge --no-ff`, dans cet ordre) : Q1/Q2 (`a8025ad`), puis N1 (`f13ef5c`). Trois conflits, tous sur la version du contrat :
   - `harmonium_core/src/tuning.rs` et `harmonium_core/README.md` : **`TUNING_VERSION` = 37**, une seule rupture pour la phase (P1 avait pris 36, Q1 37 ; aucune version 36 n'a été publiée). Le commentaire de la constante et le README du crate décrivent la rupture unique ; décision D7 de `plan.md` mise à jour.
   - `harmonium_cli/tests/fixtures/profile_d2_main.json` : conflit d'une ligne (JSON sur une ligne). Régénéré explicitement après la fusion (`HARMONIUM_UPDATE_GOLDENS=1 cargo test -p harmonium-cli profile_d2_main_note_reference`) : le fichier régénéré est **identique** à celui de Q1 (le profil distribué du test n'est touché ni par P1, ni par N1) ; `profile_d2_fixed.json` ne change pas.
   - Listes de profils des tests : N1 avait déjà ajouté `gmd_country` à `gmd_session_profile_tests.rs` et `q0_straight_feel_tests.rs` ; aucune autre liste explicite (le harnais de déterminisme et `profile_files_tests` énumèrent `StyleProfile::distributed()`).
2. **`gmd_country` sur le schéma 021** (`specs/021-sous-styles/n1/generer.py`, profil régénéré avec le labo `main` : seuls `session.toml` et un commentaire de `profile.toml` changent, les notes et motifs sont inchangés) :
   - `exposed = ["sous_style"]` ; le tempo est déjà porté par `sous_style` (`bpm` par variante), pas de groupe `tempo` séparé ;
   - `when` (règles de métier, tableau `WHEN` du générateur) : kit `power` seulement avec `contemporary` ; kit `balais` seulement avec `two_step` et `ballad` ; comping `banjo` seulement avec `two_step`, `bluegrass` et `train_beat` (décision conservatrice : le banjo sur une ballade ou un country contemporain est un mariage douteux, et `n1-country.md` ne le tranche pas) ; énergie `fort` jamais avec `ballad`. Chaque groupe garde, pour tout sous-style, au moins deux variantes tirables (vérifié au chargement par M1, et par test).
   - Tests (`harmonium_core/tests/gmd_country_profile_tests.rs`) : `exposed` ; sur 64 graines et pour chaque sous-style imposé, aucune variante interdite de kit, d'énergie ou de comping, et les variantes permises restent tirables ; une variante imposée (`kit = power`, `energie = fort` sur `ballad`) l'emporte sur sa condition.
3. **Mesure du labo** : worktree `~/orca/workspaces/harmonium_lab/i1-mesure` (branche `wquintal/021-i1-mesure`, depuis `main` du labo `dd433fc`, venv 3.12 `uv`, `corpus/<source>/raw` en liens vers `~/orca/harmonium-cache`). Le banc connaît déjà les sous-styles afro-cubains (`SUB_STYLE_GROUPS`) et country (`engine_variants` des cinq références `country_<groupe>_straight.json`) : **aucune modification du labo n'a été nécessaire** (la branche ne porte aucun commit). Commande :
   ```sh
   make styles-distance ENGINE_DIR=<worktree moteur> ENGINE_BIN=<worktree moteur>/target/release/harmonium-cli STYLES_DIST_OUT=target/i1-distance
   ```
   16 graines × 48 mesures par profil, grille par défaut puis grille utilisateur, hors ligne ; moteur `5000625` (`TUNING_VERSION` 37). Rapport complet : `~/orca/workspaces/harmonium_lab/i1-mesure/target/i1-distance/README.md` (13 styles d'E1 + `country_bluegrass`, 5 sous-styles afro-cubains, 5 sous-styles country ; les cinq références afro-cubaines sans variante moteur — guajira, guaracha, mozambique, rumba, timba — sont ignorées, dites telles). **Avant 021** : rapport du labo `references/styles-distance/README.md` (`main` du labo, moteur `18764f4`, `TUNING_VERSION` 35). Pour les sous-styles afro-cubains, « avant » est le **profil entier de `main`** (binaire `18764f4` de `harmonium/target/release`, qui ne connaît pas `--force-variant`) comparé à chaque référence de sous-style avec le même banc (`target/i1-distance-avant`) : c'est ce que l'hôte obtenait quand il demandait « cha-cha » ou « bolero ». `gmd_country` est un profil neuf : pas d'« avant » ; la ligne « profil sans imposition » en tient lieu.

## Distance avant / après

Échelle du labo : 1,0 = aussi loin que deux styles différents de la banque l'un de l'autre ; moins = plus proche. Les échelles viennent des références de profil de la banque ; N1 y a ajouté `country_bluegrass`, ce qui explique des variations de ±0,01 à ±0,03 sur les profils qu'aucune tâche n'a touchés (`pop`, `baiao`, `jazz_waltz`, `samba`) ainsi que la variation d'échantillonnage des graines.

### Distance par style (grille par défaut ; entre parenthèses : variation après − avant)

| style | profil | basse | comping | batterie | mise en place | **moyenne avant** | **moyenne après** | Δ | grille utilisateur avant → après |
|---|---|---|---|---|---|---|---|---|---|
| `baiao` | `gmd_latin_brazilian_baiao` | 1,68 → 1,71 | 1,98 → 1,89 | 1,70 → 1,74 | 0,87 → 0,89 | 1,55 | **1,56** | +0,01 | 1,58 → 1,58 |
| `ballad` | `wjazzd_ballad` | 1,46 → 1,48 | 1,64 → 1,53 | 1,71 → 1,69 | 1,19 → 1,21 | 1,50 | **1,48** | −0,02 | 1,51 → 1,49 |
| `afrocuban` | `gmd_afrocuban` | 1,43 → 1,40 | 1,45 → 1,34 | 2,16 → 2,08 | 1,09 → 0,86 | 1,53 | **1,42** | −0,11 | 1,51 → 1,37 |
| `reggae` | `gmd_reggae` | 1,50 → 1,52 | 1,70 → 1,68 | 1,49 → 1,43 | 1,01 → 1,03 | 1,42 | **1,42** | ±0,00 | 1,44 → 1,42 |
| `jazz_waltz` | `gmd_jazz_waltz` | 1,02 → 1,04 | 1,69 → 1,62 | 1,83 → 1,91 | 0,88 → 0,91 | 1,36 | **1,37** | +0,01 | 1,31 → 1,31 |
| `samba` | `gmd_latin_brazilian_samba` | 1,25 → 1,22 | 1,69 → 1,68 | 1,41 → 1,43 | 1,10 → 1,12 | 1,36 | **1,36** | ±0,00 | 1,37 → 1,36 |
| `bossa` | `gmd_latin_brazilian_bossa` | 1,11 → 0,92 | 1,20 → 1,05 | 2,14 → 2,17 | 0,81 → 0,80 | 1,31 | **1,23** | −0,08 | 1,30 → 1,22 |
| `funk` | `gmd_funk` | 1,43 → 1,45 | 1,46 → 1,27 | 1,61 → 1,45 | 0,73 → 0,75 | 1,31 | **1,23** | −0,08 | 1,33 → 1,25 |
| `swing` | `wjazzd_swing` | 0,87 → 0,88 | 1,78 → 1,72 | 1,39 → 1,30 | 0,98 → 1,01 | 1,26 | **1,23** | −0,03 | 1,17 → 1,14 |
| `pop` | `gmd_pop` | 1,14 → 1,16 | 1,33 → 1,34 | 1,46 → 1,49 | 0,81 → 0,83 | 1,19 | **1,20** | +0,01 | 1,23 → 1,25 |
| `blues_shuffle` | `gmd_blues_shuffle` | 1,29 → 1,31 | 1,33 → 1,24 | 1,62 → 1,65 | 0,47 → 0,48 | 1,18 | **1,17** | −0,01 | 1,15 → 1,14 |
| `rock` | `gmd_rock` | 1,26 → 1,12 | 1,00 → 1,01 | 1,47 → 1,45 | 0,76 → 0,78 | 1,12 | **1,09** | −0,03 | 1,15 → 1,13 |
| `country_bluegrass` | `gmd_country` | 1,30 | 1,22 | 1,00 | 0,84 | (profil neuf) | **1,09** | — | 1,15 |
| `soul` | `gmd_soul` | 1,30 → 1,32 | 1,38 → 1,19 | 1,22 → 1,24 | 0,45 → 0,46 | 1,09 | **1,05** | −0,04 | 1,08 → 1,04 |

### Sous-styles de `gmd_afrocuban` : distance à leur référence (grille par défaut)

| sous-style | | basse | comping | batterie | mise en place | **moyenne** |
|---|---|---|---|---|---|---|
| `son` | avant 021 (profil entier, moteur `18764f4`) | 1,19 | 1,56 | 2,61 | 1,84 | 1,80 |
| `son` | après (`son` imposé) | 1,20 | 1,54 | 2,60 | 1,45 | 1,70 |
| `son` | après, profil sans imposition | 1,15 | 1,37 | 2,57 | 1,07 | 1,54 |
| `son` | référence la plus proche de la ligne (moyenne) | **`songo`** (1,65) ; moyenne des autres références 1,76 | | | | |
| `cha_cha` | avant 021 (profil entier, moteur `18764f4`) | 1,22 | 1,20 | 2,62 | 1,76 | 1,70 |
| `cha_cha` | après (`cha_cha` imposé) | 1,34 | 1,32 | 2,11 | 0,63 | 1,35 |
| `cha_cha` | après, profil sans imposition | 1,21 | 1,10 | 2,48 | 1,04 | 1,46 |
| `cha_cha` | référence la plus proche de la ligne (moyenne) | **`cha_cha`** (1,35) ; moyenne des autres références 1,59 | | | | |
| `bolero` | avant 021 (profil entier, moteur `18764f4`) | 1,43 | 1,70 | 2,56 | 1,50 | 1,80 |
| `bolero` | après (`bolero` imposé) | 1,53 | 1,57 | 2,13 | 0,84 | 1,52 |
| `bolero` | après, profil sans imposition | 1,44 | 1,56 | 2,41 | 1,43 | 1,71 |
| `bolero` | référence la plus proche de la ligne (moyenne) | **`bolero`** (1,52) ; moyenne des autres références 1,70 | | | | |
| `mambo` | avant 021 (profil entier, moteur `18764f4`) | 1,60 | 1,55 | 2,70 | 1,39 | 1,81 |
| `mambo` | après (`mambo` imposé) | 1,63 | 1,76 | 2,15 | 1,47 | 1,75 |
| `mambo` | après, profil sans imposition | 1,61 | 1,60 | 2,54 | 0,82 | 1,64 |
| `mambo` | référence la plus proche de la ligne (moyenne) | **`songo`** (1,49) ; moyenne des autres références 1,62 | | | | |
| `songo` | avant 021 (profil entier, moteur `18764f4`) | 1,31 | 1,60 | 1,96 | 1,91 | 1,70 |
| `songo` | après (`songo` imposé) | 1,18 | 1,32 | 2,01 | 1,13 | 1,41 |
| `songo` | après, profil sans imposition | 1,21 | 1,48 | 1,93 | 1,21 | 1,46 |
| `songo` | référence la plus proche de la ligne (moyenne) | **`songo`** (1,41) ; moyenne des autres références 1,76 | | | | |

### Sous-styles de `gmd_country` : distance à leur référence (grille par défaut)

| sous-style | | basse | comping | batterie | mise en place | **moyenne** |
|---|---|---|---|---|---|---|
| `contemporary` | après (`contemporary` imposé) | 0,75 | 1,34 | 0,72 | 0,63 | 0,86 |
| `contemporary` | après, profil sans imposition | 0,75 | 1,31 | 0,73 | 0,52 | 0,83 |
| `contemporary` | référence la plus proche de la ligne (moyenne) | **`contemporary`** (0,86) ; moyenne des autres références 1,01 | | | | |
| `two_step` | après (`two_step` imposé) | 0,71 | 1,35 | 1,00 | 0,88 | 0,99 |
| `two_step` | après, profil sans imposition | 0,69 | 1,27 | 0,97 | 0,92 | 0,96 |
| `two_step` | référence la plus proche de la ligne (moyenne) | **`contemporary`** (0,98) ; moyenne des autres références 1,00 | | | | |
| `ballad` | après (`ballad` imposé) | 0,76 | 1,41 | 0,86 | 0,57 | 0,90 |
| `ballad` | après, profil sans imposition | 0,66 | 1,39 | 0,76 | 0,84 | 0,91 |
| `ballad` | référence la plus proche de la ligne (moyenne) | **`ballad`** (0,90) ; moyenne des autres références 1,06 | | | | |
| `bluegrass` | après (`bluegrass` imposé) | 0,66 | 1,10 | 0,78 | 1,00 | 0,88 |
| `bluegrass` | après, profil sans imposition | 0,71 | 1,36 | 0,72 | 0,96 | 0,94 |
| `bluegrass` | référence la plus proche de la ligne (moyenne) | **`bluegrass`** (0,88) ; moyenne des autres références 0,99 | | | | |
| `train_beat` | après (`train_beat` imposé) | 0,50 | 1,33 | 2,24 | 0,72 | 1,20 |
| `train_beat` | après, profil sans imposition | 0,65 | 1,42 | 1,18 | 0,92 | 1,04 |
| `train_beat` | référence la plus proche de la ligne (moyenne) | **`contemporary`** (1,11) ; moyenne des autres références 1,18 | | | | |


## Lecture

- **Corrections Q1/Q2** : les mieux placés sont `bossa` (1,31 → 1,23), `funk` (1,31 → 1,23), `soul` (1,09 → 1,05), `rock` (1,12 → 1,09), `ballad`, `swing`, `blues_shuffle` ; aucun style ne se dégrade de plus de 0,01 (`baiao`, `jazz_waltz`, `pop`). `pop` n'est touché ni par Q1 ni par Q2 : sa variation (+0,01) est celle des échelles et des graines ; `baiao` et `jazz_waltz` sont touchés par Q1 (vélocités de batterie) et restent dans le bruit de mesure.
- **`afrocuban`** (profil sans imposition : `son` 6 chances sur 10, le reste se tire) : 1,53 → 1,42 ; mise en place 1,09 → 0,86 ; batterie 2,16 → 2,08 (toujours la plus éloignée de la banque, 57 % des coups hors rôles du GMD).
- **Sous-styles afro-cubains** : sur la moyenne, `cha_cha` (1,70 → 1,35), `bolero` (1,80 → 1,52) et `songo` (1,70 → 1,41) sont nettement plus proches de leur référence que le profil de `main` ; `son` (1,80 → 1,70) et `mambo` (1,81 → 1,75) gagnent peu. **Critère 021** (chaque sous-style plus proche de sa référence que de celle du `son`) : tenu sur la moyenne pour `bolero`, `cha_cha` et `songo` ; **non tenu pour `mambo`** (1,75 contre 1,57), dont la ligne est plus proche du `songo` (1,49) que du `mambo` ; la basse et le comping de `bolero`, `cha_cha` et `mambo` (et la basse du `songo`) sont plus éloignés de leur référence que de celle du `son` (critère par couche du rapport du labo, ✗). Les références de sous-style sont de fiabilité « juste » ou « peu » (`afrocuban-sous-styles.md` du labo) : [INFERENCE] une part de l'écart tient à la référence, non au profil. À reprendre dans un prochain passage sur `gmd_afrocuban` (P1) ; non retouché ici.
- **Sous-styles country** (la banque ne distingue pas de « son » : critère adapté, la référence la plus proche de la ligne) : `contemporary`, `ballad` et `bluegrass` sont le plus proches de leur propre référence (0,86 ; 0,90 ; 0,88, contre 1,01 ; 1,06 ; 0,99 pour la moyenne des autres) ; `two_step` est à égalité avec `contemporary` (0,99 contre 0,98) et **`train_beat` est le plus éloigné** (1,20 ; sa batterie du GMD est à 2,24 de la référence Band-in-a-Box `boom_chick`, 3 styles et 12 pièces, contre 1,18 pour le profil sans imposition). Le `gmd_country` complet reste à 1,09, aussi bon que `gmd_pop` (1,20).
- **`when` et distance** : le couplage de kit, d'énergie et de banjo n'a pas de coût mesurable sur `gmd_country` (1,09 avant et après le couplage, même banque ; 1,14 après le correctif du cadran Batterie ci-dessus).

## Correctif : cadran Batterie de `gmd_country` (après la mesure ci-dessus)

Training a constaté que `SetPercussionDensity` était sans effet sur `gmd_country` (9,8 attaques par mesure aux trois crans) : les arcs (`arc.toml` et les trois arcs nommés de `session.toml`) fixaient `percussion_density` à chaque étape, et une variante d'arc passe devant le cadran de l'hôte. Corrigé en données (`n1/generer.py`, commit `d2ffe4b`) : plus aucun `percussion_density` dans les arcs ; le niveau de batterie vient du cadran, modulé par `intensity` et `density` de l'arc (courbes `percussion_intensity` et `density_percussion` de `dynamics.toml`, comme `gmd_pop`). `TUNING_VERSION` reste 37.

- Test `le_cadran_batterie_de_l_hote_change_le_nombre_d_attaques_sous_chaque_arc_et_sous_style` : 5 sous-styles × 4 arcs × 4 graines × 16 mesures ; attaques aux crans 0 < 1 < 2 partout, sauf `montee` (croissance large : sur une ballade, la première étape à l'intensité 0,55 ramène le cran 1 au niveau 0 ; exemple 452, 452, 751).
- Export CLI, 16 premières mesures, graines 1 à 6 (`--percussion 0|1|2`), total des attaques de batterie : 764, 967, 1198. Par graine le cran 2 dépasse toujours le cran 0 ; le cran 1 dépasse le cran 0 sur 3 graines sur 6 et l'égale sur les 3 autres (1, 3, 6 : `montee` ou `defaut` avec énergie `doux`), parce que l'exposition adoucie du premier chorus ramène le cran 1 au niveau 0 ; les chorus suivants le relèvent (graine 3 : 8 attaques par mesure au premier chorus aux crans 0 et 1, 12 à 17 ensuite au cran 1). C'est le comportement des autres `gmd_*` ; je n'ai pas relevé l'exposition pour le masquer.
- Distance labo de `gmd_country` (grille par défaut) : 1,088 → 1,141 (**+0,052**, juste au-dessus de la limite de 0,05 demandée ; grille utilisateur 1,151 → 1,176) ; batterie 1,00 → 1,21, les autres couches inchangées ; toujours sous `gmd_pop` (1,20). Les arcs ne forçaient plus des niveaux choisis : l'écart vient de la batterie au cran par défaut de la mesure. Sous-styles (moyenne à leur référence) : `contemporary` 0,86 → 0,89, `ballad` 0,90 → 0,95, `bluegrass` 0,88 → 0,94, `two_step` 0,99 → 1,05, `train_beat` 1,20 → 1,23. Les chiffres de country plus haut dans ce document sont ceux d'avant le correctif.
- Déterminisme natif = wasm : 201 / 201 après le correctif. Aucun golden de `gmd_country` n'existe (`profile_d2_*` ne le concerne pas).
- `gmd_rock` fixe aussi `percussion_density` dans son `arc.toml` (variantes de l'exposition) : même effet possible sur son cadran ; non touché ici.

## Limites

- Aucune écoute. Les valeurs de `WHEN` de `gmd_country` sont des règles de métier non écoutées.
- `mambo` (afro-cubain) et `train_beat` (country) ne passent pas le critère de distance ; ils sont livrés tels quels pour l'écoute de William, pas retouchés (hors périmètre de l'intégration).
- Les feels ternaires du country ne sont pas couverts (décision D1 de N1).
- Le tableau « avant » des styles vient du rapport du labo à `18764f4` ; celui des sous-styles afro-cubains d'une exécution de cette tâche avec ce même binaire.

## Acceptation (branche intégrée, 2026-12-06)

Machine très chargée (charge de 10 à 30) ; commandes lancées en arrière-plan, sorties dans `/tmp/i1-accept/`.

| Commande | Résultat |
|---|---|
| `cargo test --workspace -q --no-fail-fast` | **vert** après la seconde fusion de Q1/Q2. Premier passage : 4 cibles rouges (`gmd_styles_profile_tests`, `gmd_latin_brazilian_bossa_profile_tests`, `gmd_latin_brazilian_samba_profile_tests`, `gmd_funk_neworleans_profile_tests`) : des tests de profil qui codaient les anciennes fenêtres de basse et familles de voicings de Q2 ; corrigés par Q1 (`71eafbc`, fusionné), les cinq cibles concernées (avec `gmd_country_profile_tests`, 12 tests) rejouées vertes. `seek_to_bar_64_under_50ms` est passé dans ce passage ; `profile_d2_main_note_reference` aussi, sans régénération |
| `cargo test -p harmonium --features odin` | vert (`exit 0`) |
| `cargo test -p harmonium_bevy` | vert |
| `cargo check -p harmonium_studio` | vert |
| `harmonium_determinism/scripts/run.sh` (`WASM_BINDGEN` = 0.2.108 du cache wasm-pack) | natif = wasm : 201 / 201 fichiers identiques |
| `cargo +nightly fmt --all --check` | vert après `cargo +nightly fmt` sur `gmd_country_profile_tests.rs` (mon test) |
| `cargo clippy --workspace --all-targets` | `exit 0` ; 864 lignes `warning` dans le journal (essentiellement `unwrap`/`expect` des tests, lint du dépôt). **Aucun avertissement sur une ligne modifiée par la branche** (rapprochement des positions d'avertissement avec `git diff -U0` depuis la base de `main`) sauf un, `type_complexity` dans mon test, corrigé (alias de type). [INFERENCE] « sans avertissement nouveau par rapport à `main` » n'est pas mesuré par un second passage de clippy sur `main` (pas de second répertoire `target`, disque : 11 Go libres) |

`profile_d2_main.json` (profil distribué du test D2) et `profile_d2_fixed.json` : inchangés par l'intégration (régénération explicite faite, fichiers identiques). Les autres dumps ne sont pas comparés à `main` ici (le harnais compare natif et wasm, pas `main`) : [INFERENCE] les profils hors `gmd_afrocuban`, `gmd_country` et Q1/Q2 gardent leurs notes, aucune de ces tâches ne les touchant.

## Reste à faire (non traité ici)

- Écoute de William : `gmd_afrocuban` (cinq sous-styles, clave), `gmd_country` (liens dans `n1-country.md`), profils de Q1/Q2 (liens dans `q1-corrections.md`).
- `mambo` afro-cubain et `train_beat` country hors critère de distance (voir Lecture).
- Training : clés i18n `styles.gmd_country.variants.sous_style.<nom>` et ligne country de la table iReal (`n1-country.md`) à ajouter sur `harmonium_training` `feat/021-sous-styles`.
