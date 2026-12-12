# P1 — Profil pilote `gmd_afrocuban` : cinq sous-styles et une clave imposable

> **Note R2 (`r2-reprises-batterie.md`).** Le kit de `cha_cha`, `bolero`, `mambo` et `songo` est remesuré avec la grosse caisse GM 35 (`TUNING_VERSION` 46) ; les valeurs de kit ci-dessous sont celles d'avant.

**Statut** : livrée le 2026-12-06 sur `feat/021-sous-styles` (après M1, `01fd097`), `TUNING_VERSION` 36. **Écoute de William en
attente** : le pilote n'est pas déclaré fini avant. Plan : [`plan.md`](plan.md) ; moteur : [`m1-moteur.md`](m1-moteur.md) ;
mesures : `harmonium_lab references/styles/afrocuban-sous-styles.md` (L1) ; profil : `profiles/gmd_afrocuban/README.md`,
« Sous-styles ». Données écrites par [`p1/construire.py`](p1/construire.py) (idempotent, marqueurs `# p1:début` / `# p1:fin`).

## Ce qui est livré

| Livrable | Où |
|---|---|
| `harmonium-cli --export … --force-variant <groupe>=<nom>` (répétable ; groupe ou nom inconnu : erreur qui liste les noms ; `requires = "export"`) | `harmonium_cli/src/{main,export}.rs`, `harmonium_cli/README.md` |
| Groupes exposés `sous_style` (`son` 6, `cha_cha`, `bolero`, `mambo`, `songo` 1) et `clave` (`trois_deux`, `deux_trois`, `au_hasard` 2) ; `tempo`, `kit`, `energie`, `arc` couplés par `when` ; étiquettes de comping, de batterie et de basse réglées par le sous-style | `session.toml` (49 variantes, 11 groupes) |
| Banques par sous-style : 25 gabarits de basse (les 4 de 019, étiquetés `son`, et 21 nouveaux), 36 motifs et 72 phrases de comping, 72 patterns et 144 phrases de batterie, 5 arcs nommés, 2 voix (`hat_open`, `crash`), gratté d'arpège (`spread`) | `profile.toml`, `percussion.toml`, `session.toml` |
| `meter.min_bpm..max_bpm` 105–128 → **80–200** | `profile.toml` |
| `TUNING_VERSION` 36 ; `profile_d2_main.json` régénéré (`HARMONIUM_UPDATE_GOLDENS=1`, **seule l'étiquette de version change** : les notes des autres profils sont identiques) | `harmonium_core/src/tuning.rs`, `harmonium_cli/tests/fixtures/` |
| Contrat du `son` (B3, imposé `sous_style=son`) et contrat des sous-styles (8 tests) | `harmonium_core/tests/gmd_afrocuban_{profile,sous_styles}_tests.rs` |

## Les sous-styles : valeurs et sources

Légende : **M** = mesuré par L1 (source entre parenthèses) ; **métier** = règle écrite faute de source (principe VII). Tempos en
noires par minute (convention du moteur, L1 § 3). Détail et licences : README du profil.

| | `son` | `cha_cha` | `bolero` | `mambo` | `songo` |
|---|---|---|---|---|---|
| **Tempo** | 105–128 (poids 3) puis 129–170 (poids 2) ; M : G2G 131–168, IEMP 136–212 ; GMD 105–128 | 112–135 ; M : G2G 116–140, archives 121–134, ballroom 120–124 | 80–110 ; M : G2G 91–105, archives 72–117, ballroom rumba 88–100 | 120–145 (poids 3) et 175–200 (poids 2) ; M : bimodal, G2G 108–218 | 105–130 ; M : GMD 112–120, G2G 105–210 |
| **Basse** | les 4 gabarits de 019 (le un joué, anticipation) | `x.....x.x.....x.` 18 %, `x...x.x.....x.x.` 12 %, `x.....x.x...x...`, le un joué, sans anticipation ; vélocité 80 (G2G, archives) | `x.....x.x...x...` **38 %**, `x.....x.x.....x.` 17 %, `x.` seul 3,7 % ; vélocité 73 (G2G, LMD, archives) | `x.......x...x...` 15 %, `...x..x....x..x.` 10 %, `x.....x.x...x...`, `x..x..x.x..x..x.` (archives) ; vélocité 89 | `......x...x.x.x.` 19 %, `x.....x...x.x.x.` 13 %, le un rare, anticipation 78 % ; vélocité 86 (G2G) |
| **Comping** | 12 motifs de 019 (métier), aligné sur la clave | `x...x...x.x.x...`, `x.x...x.x.x...x.`, `x...x...x...x...` ; vélocité 65 (G2G) | arpégé, `x.x.x.x.x.x.x.x.`, vélocité 56 (G2G) ; gratté `spread` : métier | `x...x...x.x.x.x.`, `..x...x.x...x...`, `.xxx.x.x.xxx.x.x` ; vélocité 61 (G2G) | `..x.x.x...x...x.`, `..x...x...x...x.`, `.x.xxx.x.xxx..x.` ; vélocité 67 (G2G) |
| **Batterie** | kits « afrocuban » et « rhumba » du GMD (M) | probabilités par pas : médiane G2G et archives (M) | médiane G2G, LMD, archives (M) | médiane G2G, archives, LMD (M) | **GMD songo** (poids 2) et G2G (poids 1) (M) |
| **Percussion latine** | clave son, congas, cloche, bongos… (métier, 019) | güiro `x...x.x.x...x.x.`, cloche en noires, maracas, bongo, conga (M : G2G) | bongo martillo, maracas, cloche clairsemée, conga (M : G2G) | conga en croches, güiro `x..xx..xx..xx..x`, cloche variable, timbale, maracas (M : G2G) | cloche `x.......x.......`, conga en croches, güiro, timbale `......x...x.x.x.` (M : GMD, G2G) |
| **Métier** | tout (019) | pas de clave ; kits sans power | **balais** (kit 40), énergie basse, écart d'arpège 16 / 12 ms | **cuivres au sommet** (`mambo_cuivres`), énergie haute | caisse claire en cascara sans balais |

Les valeurs de L1 se contredisent parfois (son : le tumbao de G2G anticipe à 64 %, celui d'IEMP à 12–17 %). Le **`son` garde donc
l'existant** (l'instruction : « défaut proche de l'existant ») ; ses tempos sont élargis aux plages de L1 (105–170).

## Décisions prises en l'absence du propriétaire

1. **`son` = l'existant**, gabarits de basse étiquetés `son` (sous des étiquettes, le plan de basse se tire **à chaque chorus**
   au lieu d'une fois par air : seul changement de comportement du `son` hors tempo et arcs).
2. **Clave** : trois variantes lisibles (`trois_deux`, `deux_trois`, `au_hasard` = `either`, poids 2 comme le défaut d'avant).
   Seul le `son` joue la clave (L1 : aucune clave détectée en cha-cha, bolero, songo ; mambo : 8 fichiers sur 32 en forme
   « une mesure » seulement) ; imposer une clave à un autre sous-style est sans effet, **l'hôte peut ne la proposer que pour `son`**.
3. **Mambo bimodal** (L1 : ≈ 120–145 et 175–235) : deux modes, le lent plus pesant (3 contre 2) ; le plan visait 160–200.
4. **Tempo du bolero 80–110** (plan : 68–92) et du `son` 105–170 (plan : 95–125), selon L1 § 6 ; `min_bpm` 80 (plan : 68).
5. **Balais** : kit 40 permis au seul bolero (aucun MIDI n'en mesure) ; l'arc `orchestre` (balais en exposition) reste au `son`.
6. **Arpège du bolero** : étalement des notes de l'accord (`spread`, 16 ms vers le bas, 12 ms vers le haut, 3 notes) ; un coup de
   comping ne peut pas jouer des notes séparées. Valeurs de métier ; `spread` ne touche que les coups qui déclarent une
   direction (les autres sous-styles n'en ont pas).
7. **Sources NC** (Groove2Groove CC BY-NC 4.0, IEMP CC BY-NC-ND 4.0) : seuls des agrégats (probabilités par pas, motifs x/.,
   tempos) entrent dans le profil ; mentions dans `[meta] corpus` et le README. **Statut à confirmer par le propriétaire.**
8. **Vélocités des kits** : celles de 019 (niveau de service) ; celles de G2G, LMD et des archives sont celles de séquenceurs
   saturés (L1 : « non comparables ») et ne sont pas copiées.
9. **Tests** : le contrat de B3 devient celui de `sous_style=son` (chaque flux l'impose) ; tempo : deux modes ; onze tirages.

## Mesure du labo

Worktree `~/orca/workspaces/harmonium_lab/p1-mesure` (branche `wquintal/021-p1-mesure`, **rebasée sur le `main` du labo `8853b14`** : références
remesurées et échelle par paires de styles corrigée, L3 ; venv Python 3.12 via `uv` : `requires-python >= 3.11`, le `python3` du poste
est 3.10). Moteur `feat/021-sous-styles`, binaire release :

```sh
make styles-distance ENGINE_DIR=<worktree moteur> ENGINE_BIN=<worktree moteur>/target/release/harmonium-cli \
  STYLES_DIST_OUT=target/p1-distance \
  STYLES_DIST_ONLY="afrocuban afrocuban_son afrocuban_cha_cha afrocuban_bolero afrocuban_mambo afrocuban_songo"
```

16 graines × 48 mesures par sous-style (variante imposée par `--force-variant sous_style=<nom>`), grille par défaut du profil ; 1,0 =
écart typique entre deux styles de la banque (échelle corrigée de L3). Toutes les valeurs ci-dessous sont de cette passe finale.

### Critère du plan : sous-style généré plus proche de sa référence que de celle du `son`

Cellule : distance à **sa** référence / distance à la référence du `son` ; ✓ = plus proche de la sienne.

| sous-style généré | basse | comping | batterie | mise en place, tempo, swing | **moyenne** |
|---|---|---|---|---|---|
| `bolero` | ✗ 1,51 / 1,40 | ✗ 1,56 / 1,39 | ✓ 2,11 / 2,33 | ✓ 0,83 / 1,59 | **✓ 1,50 / 1,68** |
| `cha_cha` | ✗ 1,32 / 1,18 | ✗ 1,31 / 1,30 | ✓ 2,08 / 2,31 | ✓ 0,62 / 1,02 | **✓ 1,33 / 1,45** |
| `mambo` | ✗ 1,61 / 1,13 | ✗ 1,73 / 1,38 | ✓ 2,13 / 2,22 | ✗ 1,45 / 1,44 | **✗ 1,73 / 1,54** |
| `songo` | ✗ 1,16 / 1,15 | ✓ 1,30 / 1,36 | ✓ 1,98 / 2,78 | ✓ 1,12 / 1,20 | **✓ 1,39 / 1,62** |

**Trois sous-styles sur quatre passent le critère moyen (`bolero`, `cha_cha`, `songo`) ; le `mambo` non.** Matrice complète (moyenne des
couches mesurées ; en gras : la référence la plus proche de la ligne) :

| généré \ référence | `bolero` | `cha_cha` | `mambo` | `son` | `songo` |
|---|---|---|---|---|---|
| `bolero` | **1,50** | 1,56 | 1,87 | 1,68 | 1,58 |
| `cha_cha` | 1,69 | **1,33** | 1,68 | 1,45 | 1,45 |
| `mambo` | 1,83 | 1,55 | 1,73 | 1,54 | **1,48** |
| `son` | 1,91 | 1,68 | 1,72 | 1,67 | **1,63** |
| `songo` | 1,84 | 1,64 | 1,84 | 1,62 | **1,39** |
| défaut (sans variante) | 1,69 | **1,44** | 1,62 | 1,52 | 1,44 |

**Pourquoi le `mambo` ne passe pas, et pourquoi les couches basse et comping échouent pour presque tous.** La distance d'une couche à un
style est la **moyenne sur ses sources admises**. La référence du `son` n'a pour source directe admise que Groove2Groove (propre,
quantifié) pour la basse et le comping ; celle du `mambo` en a trois (Groove2Groove, LMD, archives MIDI), dont deux séquencées et saturées
(vélocité moyenne du comping 85–89 contre 61 chez G2G, étendue de la basse 38 à 48 demi-tons contre 17, 6,7 notes de basse par mesure
contre 3,6 dans les archives, répétition rythmique plus faible, notes détachées 24–37 % contre 3 %). Aucune donnée de profil ne les
rapproche toutes ensemble. En **restreignant les références à Groove2Groove, la source commune** à tous les sous-styles, le critère
passe pour les quatre :

| généré | sa référence (G2G seul) | référence du `son` (G2G seul) |
|---|---|---|
| `cha_cha` | **1,27** | 1,45 |
| `bolero` | **1,34** | 1,68 |
| `mambo` | **1,45** | 1,54 |
| `songo` | **1,58** | 1,62 |

(Calcul : mêmes accumulateurs et échelles que `make styles-distance`, références réduites à la source `groove2groove`, par un
script jetable, hors dépôt.) **Je n'ai pas poussé le mambo plus loin** : pour passer le critère moyen il faudrait copier les
vélocités et le jeu de LMD et des archives, que L1 déclare non comparables (principe VII, honnêteté de la mesure). C'est à
William (ou à L3) de dire si le critère doit se calculer sur la source commune.

Les distances absolues restent hautes (1,3 à 1,7) : tierce et septième ensemble du comping (0,8 contre 0,1–0,2 mesuré),
vélocité et variance des vélocités, micro-timing du comping, étendue de la basse : réglages du profil entier, pas du sous-style
(listés par le rapport du labo, « Les plus grands écarts »), **hors périmètre de P1**.

### Le profil sans imposition ne se dégrade pas

Distance à `afrocuban.json`, grille par défaut, 16 graines × 48 mesures, **même binaire, même labo**, profil de `2d3acad` (avant les
données de P1, passé par `--profiles-dir`) contre profil de P1 : **1,53 → 1,40** (basse 1,43 → 1,38 ; comping 1,45 → 1,32 ;
batterie 2,16 → 2,05 ; mise en place 1,09 → 0,85) ; grille utilisateur de training 1,51 → 1,35. Aucune dégradation (limite : +0,05).

## Limites

- **Aucune écoute** : le mixage de 019 vaut pour les cinq sous-styles, non réglé par sous-style ; cloche, balais, cuivres, arpège sont
  des règles de métier.
- **Mambo** : ne passe pas le critère moyen du labo (voir plus haut).
- **Les mesures de L1 sont « juste » ou « peu »** pour tous les sous-styles (une seule source d'éditeur, Band-in-a-Box) ; la batterie
  du mambo n'est mesurée par aucune source ; la cloche n'a pas de figure dominante.
- **Clave** : seul le `son` joue la clave ; mambo, cha-cha, bolero et songo l'ignorent. Le sélecteur de clave de training a un sens
  pour le `son` seulement.
- **Arpège du bolero** : un coup de comping, un accord étalé ; pas de notes séparées.
- **Tonalité et mode** : une boucle de grille ne dépend toujours pas du mode tiré (limite de 019).
- **Taille** : `percussion.toml` passe de 2 473 à 7 150 lignes environ (108 patterns, 216 phrases) : un coup par ligne comme 019, généré.

## Écoute pour William (à ouvrir par William : aucun lien n'est ouvert par P1)

Le sous-style tiré dépend de la graine (`son` 60 %). Graines dont le tirage libre donne le sous-style voulu (tirage du CLI ; même
tirage dans le studio, **[INFERENCE]** non vérifié sans l'ouvrir) :

| Sous-style | Liens |
|---|---|
| `son` (tempo, kit) | `harmonium://open?profile=gmd_afrocuban&seed=2` (anime 163), `seed=4` (posé 115, clave 2-3), `seed=6` |
| `cha_cha` | `harmonium://open?profile=gmd_afrocuban&seed=8` (133), `seed=16` (129) |
| `bolero` | `harmonium://open?profile=gmd_afrocuban&seed=9` (89, kit room), `seed=37` (99) |
| `mambo` | `harmonium://open?profile=gmd_afrocuban&seed=13` (137), `seed=19` (132, power), `seed=20` |
| `songo` | `harmonium://open?profile=gmd_afrocuban&seed=1` (121, power), `seed=7`, `seed=17` |

Imposer un sous-style ou une clave dans le studio ou le REPL (les liens `open` n'ont pas de paramètre de variante) :

```
variant sous_style bolero
variant clave deux_trois
```

À l'export : `harmonium-cli --export --bars 48 --profile profiles/gmd_afrocuban --seed 9 --force-variant sous_style=mambo --record-midi /tmp/m.mid`.
À écouter en particulier : le **bolero** (arpège, balais : `variant sous_style bolero` puis `variant kit balais`), le **mambo** aux deux
tempos (les graines 13, 19, 20 tirent le mode lent ; le mode vif sort avec `variant sous_style mambo` sur les graines 1 à 3, 191 à 200 BPM),
le **songo** (batterie en cascara), le **cha-cha** (güiro, cloche en noires), et le `son` avec la clave imposée dans les deux sens.

## Vérifications exécutées

- `cargo test --workspace -q --no-fail-fast` : tout passe sauf (avant correction) la référence D2 et le contrat de B3, mis à jour (voir
  ci-dessus) ; `cargo test -p harmonium_core --test gmd_afrocuban_profile_tests` (16) et `--test gmd_afrocuban_sous_styles_tests` (8) verts ;
  `cargo +nightly fmt --all --check` ; clippy : aucun avertissement nouveau (ceux des tests existants sont inchangés).
- `cargo test -p harmonium --features odin`, `cargo test -p harmonium_bevy`, `cargo check -p harmonium_studio` : verts.
- `harmonium_determinism/scripts/run.sh` : **natif = wasm, 195 / 195 fichiers identiques** (`WASM_BINDGEN` = le CLI 0.2.108 du cache
  de wasm-pack : le CLI n'est pas dans le `PATH` de ce poste).
