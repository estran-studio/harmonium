# 021/I2 : intégration du lot 1 (G1, G2, G3, G4, R2) et dates des styles dans le studio

Intégration de cinq PR du moteur dans `main` (base `0d52986`, `TUNING_VERSION` 41) en **une seule rupture**, `TUNING_VERSION` **47**, plus l'horodatage du style et des sous-styles dans le studio. William a demandé la fusion (« merge tout ça ») le 12 décembre ; **rien n'a été écouté** : aucun studio, aucun son pendant cette tâche. L'écoute de tout le lot reste à faire sur `main`.

## 1. Fusions

Ordre : #49 (R2, reprises de la batterie, version 46), #45 (G1, funk et blues, 42), #47 (G2, bossa, 43), #46 (G3, swing, 44), #44 (G4, reggae, 45), chacune `--no-ff`. Conflits résolus à la main :

| Fichier | Conflit | Résolution |
|---|---|---|
| `harmonium_core/src/tuning.rs` | commentaire et valeur de `TUNING_VERSION` (chaque branche prend le sien) | 47 ; le commentaire résume R2, G4, G3, G2, G1 puis garde, mot pour mot, l'historique 41 et antérieur |
| `harmonium_cli/tests/fixtures/profile_d2_main.json` | une seule ligne JSON, étiquette de version | régénérée explicitement (`HARMONIUM_UPDATE_GOLDENS=1 cargo test -p harmonium-cli --bin harmonium-cli profile_d2`) : **seule l'étiquette change** (`TUNING_VERSION:41` → `47`), toutes les notes de la référence sont celles de `main` |
| `profiles/README.md` | entrées de phase (R2, G4), liste des profils dont `sous_style` ne se change pas à chaud | toutes les entrées gardées ; liste : `gmd_afrocuban`, `gmd_country`, `gmd_latin_brazilian_bossa`, `gmd_reggae`, `wjazzd_swing` |

Aucun autre goldens n'a changé (`style_profile_tests`, `snapshot_stream_tests` : verts sans régénération). Les numéros 42 à 46 cités dans les README de profil et les comptes rendus G1–G4, R2 sont ceux des branches : ils n'ont jamais existé sur `main` (dit dans `profiles/README.md`, `harmonium_core/README.md` et le commentaire de `tuning.rs`).

## 2. Champ de variante `updated`

`SessionVariant.updated: Option<String>` (`harmonium_core/src/compose/session.rs`) : date calendaire `AAAA-MM-JJ` de dernière modification, **validée au chargement** (`session.variants[v].updated`, années bissextiles comprises), **non revendiquée** (aucun conflit entre groupes), absente = rien de sérialisé : dumps, snapshots, flux et `TUNING_VERSION` ne bougent pas (test `la_date_d_une_variante_est_publiee_sans_agir_sur_la_musique` : mêmes snapshots avec et sans date, sur trois graines). Documenté dans `profiles/README.md` (« Date d'une variante »).

Données : les 28 variantes des groupes exposés des sept profils distribués concernés. Source : l'historique git des PR qui ont créé ou changé **ce que la variante joue** (pas la documentation).

| Profil | Variantes | `updated` | PR |
|---|---|---|---|
| `gmd_afrocuban` | `son` | 2026-12-10 | H2 (#42) : dernier changement du `son` (boucles d'accords) ; P2 et P3 plus anciens, R2 ne le touche pas |
| | `cha_cha`, `bolero`, `mambo`, `songo` | 2026-12-11 | R2 (#49) : kit remesuré |
| | `trois_deux`, `deux_trois`, `au_hasard` (`clave`) | 2026-12-06 | P1 (#36), jamais retouchées (`git log -L` sur leur bloc) |
| `gmd_country` | les cinq | 2026-12-11 | R2 (#49) : batterie regénérée pour tous les sous-styles |
| `gmd_latin_brazilian_bossa` | `bossa`, `slow_bossa` | 2026-12-11 | G2 (#47) |
| `wjazzd_swing` | `slow`, `medium`, `medium_up`, `up_tempo` | 2026-12-11 | G3 (#46) |
| `gmd_reggae` | `one_drop`, `rockers`, `steppers` | 2026-12-11 | G4 (#44) |
| `gmd_funk`, `gmd_blues_shuffle` | groupe `grille` : `vamp`, `pont`, `mobile` ; `classique`, `jazz`, `mineur` | 2026-12-11 | G1 (#45) |

Les générateurs écrivent le champ (constante `UPDATED` de chacun, commentée) : `p1/construire.py` (afro-cubain, une date par variante), `n1/generer.py` (country), `g1/construire.py`, `g2/construire.py`, `g4/construire.py`. G3 (swing) n'a pas de générateur : le champ est écrit à la main dans `profiles/wjazzd_swing/session.toml`. Vérifié : `p1`, `g2`, `g1` rejoués sur l'arbre (sorties identiques octet pour octet à l'arbre daté) ; `n1` : `session_toml()` rejoué (modules du labo non installés dans cet environnement : `mido` remplacé par un bouchon, seule la section session est comparée) identique ; `g4` rejoué : une seule différence, un commentaire d'arc que le générateur écrit et que le fichier de G4 n'a pas (antérieure à cette tâche, fichier laissé tel quel).

Test (`harmonium_core/tests/sous_styles_tests.rs`) : toute variante d'un groupe exposé d'un profil distribué porte un `updated`.

## 3. Dates dans le studio

Écran Live (`harmonium_studio`), sur l'API publique du moteur (`StyleProfile`), sans nom de style dans le code :

- **Style** : à droite du combo « Style », texte faible « updated 2026-12-12 » ; infobulle qui dit d'où vient la date.
  - Profil distribué : date d'auteur du dernier commit qui touche `profiles/<id>/` hors `README.md`. `harmonium_studio/build.rs` la lit **une fois** dans l'historique git (`git log --name-only -- profiles`) et écrit la table `dates::PROFILE_DATES` (`$OUT_DIR`). Sans historique exploitable (pas de dépôt, git absent, **clone superficiel**), la table est vide (`HISTORY_AVAILABLE = false`) : rien n'est écrit plutôt qu'une date fausse. Reconstruit quand `profiles/`, `build.rs` ou le reflog du worktree changent.
  - Dossier désigné par son chemin (lien `profile=/chemin`, « Profile folder » de l'atelier) : « updated 2024-03-15 (files) », date locale de modification la plus récente des fichiers du dossier (`ProfileWatch::newest_modification`). Un dossier trouvé par identifiant (`profile=<id>` : le `profiles/<id>` du dépôt, surveillé) garde la date de l'historique : ses fichiers n'ont que la date du checkout.
- **Sous-styles** : chaque entrée de la liste déroulante d'un groupe exposé, « bolero · 2026-12-10 » (nom seul quand le profil ne donne pas de date). La date vient de `SessionVariant::updated`, lue par `live::variant_groups` (`VariantGroup.variants: Vec<VariantChoice { name, updated }>`, qui remplace `names`).
- CI : `fetch-depth: 0` pour le job de tests (`quality.yml`) et le build du site (`site.yml`), sans quoi les dates seraient absentes du site publié et le test ci-dessous se tairait.

Tests : `harmonium_studio/tests/dates_tests.rs` (**aucune date de sous-style postérieure à celle de son profil**, couverture des 33 profils distribués quand l'historique existe, table vide sans historique, libellés, vue Live d'un profil distribué = ce que le profil publie), `live_tests.rs` (la vue porte les dates), `live_screen_tests.rs` (entrées « bolero · 2026-12-01 », « mambo · 2026-12-09 », « son » sans date ; texte « updated … » à côté du style), `open_tests.rs` (« updated 2024-03-15 (files) » pour un dossier par chemin ; date de l'historique pour un id).

Décision : la date du profil **comprend** le commit qui ajoute les `updated` aux `session.toml` : les sept profils du lot affichent la date de l'intégration (2026-12-12) même si leur dernier changement musical est du 11. La date du sous-style, elle, reste celle du changement musical.

## 4. Acceptation

Voir la PR d'intégration (corps) pour les commandes et sorties.
