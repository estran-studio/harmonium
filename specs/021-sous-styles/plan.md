# Phase 021 — Sous-styles : variantes de style déclarées, couplées, imposables

**Statut** : ouverte le 2026-12-06. Pilote : `gmd_afrocuban`. Décision de William (2026-12-06) : « ok pour la
proposition sous-style, spec 021 avec afrocuban comme pilote ». Phase en cours à côté : 020
(`specs/020-qualite-des-styles/plan.md`, vague 2 à relancer).

## Problème

Un style iReal ou un choix de l'utilisateur désigne souvent une **variante** d'un style existant plutôt qu'un
style nouveau : « Son Montuno 3-2 », « Cha-Cha-Chá », « Bolero », « Mambo », « Songo » sont tous joués
aujourd'hui par `gmd_afrocuban`, au même tempo (105–128), avec la même section latine et une clave tirée par
air que l'hôte ne peut pas choisir (`t1-usage-training.md` § 2, lignes ✗ et ~). Le moteur a déjà les briques
(variantes de session tirées par graine, tags de comping, de batterie et de basse, imposition par
`ForceSessionVariantNamed`), mais trois manques empêchent d'en faire des sous-styles :

1. **Aucun groupe n'est déclaré « choix de l'utilisateur ».** Training (`harmonium_practice/src/sounds.rs`)
   s'interdit de lire un nom de groupe pour décider quoi que ce soit ; un groupe couplé (qui règle tempo, kit et
   tags à la fois, comme `rythme` de `wjazzd_swing`) n'y est jamais proposé.
2. **Les groupes sont indépendants** (A7, manque 15 : « balais à 180 BPM, kit power au tempo lent ») : un
   sous-style lent ne peut pas restreindre le tempo, le kit ou l'énergie tirés par les autres groupes, sauf à
   tout fondre dans un seul groupe et perdre la variété par graine.
3. **La clave n'est pas imposable** : `[clave] direction` vaut pour tout le profil, `either` la tire par air.

## Décisions

- **D1 — Règle de découpe.** Un **nouveau profil** quand la variante change le mètre, les pas par mesure, la
  courbe de swing ou toutes les banques de motifs (ex. afro 12/8, bembé 6/8). Sinon, un **sous-style** : une
  variante d'un groupe de session déclaré exposé.
- **D2 — Groupes exposés, en données.** `[session] exposed = ["<groupe>", …]` : groupes que l'hôte peut proposer
  à l'utilisateur et imposer (`ForceSessionVariantNamed`). Le moteur ne fait rien de plus de cette liste
  (aucun nom de style ni de groupe dans l'algorithme, principe V) ; elle est publiée dans le profil pour l'hôte.
  Chaque nom doit être un groupe existant ; toutes ses variantes doivent avoir un nom unique dans le groupe.
- **D3 — Couplage déclaré.** Une variante peut porter `when = { <groupe> = ["<nom>", …], … }` : elle n'est
  **tirable** que si chaque groupe cité a tiré (ou s'est vu imposer) l'un des noms listés. Le groupe cité doit
  **précéder** dans l'ordre d'apparition (tirage en un passage). Pour toute combinaison des groupes cités, au
  moins une variante du groupe doit rester tirable (vérifié au chargement). Le tirage du groupe se fait sur son
  propre flux, parmi les variantes tirables, poids conservés. Une variante **imposée** par l'hôte l'emporte
  toujours (même hors de sa condition) ; les groupes qui en dépendent se retirent parmi leurs variantes
  tirables. Sans `when` dans le profil : flux, dumps et rendus identiques à ceux d'avant.
- **D4 — Clave par variante.** Champ de variante `clave = "three_two" | "two_three" | "either"` : remplace
  `[clave].direction` pour la session (exige `[clave]` dans le profil). Revendiqué comme tout autre champ (deux
  groupes ne règlent jamais la clave).
- **D5 — Pas d'héritage de profils** dans cette phase (`[files]` partage déjà des fichiers entre dossiers).
- **D6 — Côté training** (hors dépôt, constitution 4.5.0) : sélecteur « Variante » qui lit `session.exposed`,
  libellés `styles.<id>.variants.<groupe>.<nom>` ; la table iReal → profil devient iReal → (profil, sous-style,
  clave). Demande rédigée dans `training-demande.md` et spec côté `harmonium_training`.
- **D7 — `TUNING_VERSION` 37** pour la phase (35 est pris par E16 sur `main` ; les réservations 35–38 de la
  vague 2 de 020 sont caduques et à refaire). Décision d'intégration (I1, 2026-12-06) : P1 avait pris 36 et Q1 37 ;
  la phase ne fait qu'**une seule rupture** (sous-styles de `gmd_afrocuban`, profil `gmd_country`, corrections de
  données Q1 et Q2). Les comptes rendus `p1-afrocubain.md` et `q1-corrections.md` parlent encore de 36 pour P1 :
  lire 37. Fusion avec `main` (I2, 2026-12-07) : E18 (PR #35) a publié **36** ; la phase reste **37**, au-dessus,
  et reprend E18 sur `gmd_afrocuban` et `gmd_country` (leurs courbes de vélocité ne décroissent pas déjà).

## Pilote `gmd_afrocuban`

Groupe exposé `sous_style` et groupe exposé `clave`. Sous-styles visés (noms de données, libellés à traduire) :

| Variante | Tempo (BPM, cible) | Ce qui change |
|---|---|---|
| `son` | 95–125 | l'existant : montuno, tumbao anticipé, cloche et clave son |
| `cha_cha` | 108–128 | güiro et cloche sur les noires, basse sur 1 et le « et » de 2 / 4, montuno à croches régulières, pas de tumbao anticipé |
| `bolero` | 68–92 | bongó martillo, maracas, basse 1 et 3, accords arpégés, balais permis, intensité basse |
| `mambo` | 160–200 | cloche de mambo sur les temps, montuno dense, cuivres possibles, énergie haute |
| `songo` | 100–130 | batterie songo (GMD `latin/brazilian-songo` mesuré), basse plus libre, caisse claire en cascara |

Les plages de tempo du profil (`meter.min_bpm..max_bpm`) s'élargissent pour couvrir 68–200 ; les groupes `tempo`,
`kit`, `energie` deviennent conditionnels à `sous_style` (D3). Toute valeur musicale vient des mesures du labo
quand une source existe (GMD songo, références afro-cubaines ajoutées en 021) ; sinon règle de métier écrite comme
telle dans le README du profil (principe VII).

## Tâches

| Tâche | Contenu | Dépend de |
|---|---|---|
| **M1** | Moteur : `exposed`, `when`, `clave` de variante ; validation, chemins d'erreur, interaction avec `ForceSessionVariant*` ; tests de contrat ; `profiles/README.md` | — |
| **L1** | Labo : références afro-cubaines par sous-style (GMD songo et afrocuban, corpus du web étiquetés cha-cha, mambo, bolero, son), mesures comparables à `references/styles/afrocuban.json` | — |
| **L2** | Labo : banque de référence par style agrandie et classée (sources du web, étiquettes croisées), manifestes, mesures S1 rejouées | — |
| **L3** | Labo : distance généré ↔ banque par style (les 13 styles d'E1), base avant 021, rejouée après L2 | — |
| **P1** | Profil pilote `gmd_afrocuban` sur M1 et L1, `TUNING_VERSION` 37 (cf. D7), dumps et goldens | M1, L1 |
| **T1** | Demande training et spec côté `harmonium_training` (sélecteur, table iReal) | M1, P1 |

## Acceptation

Commune (toute tâche moteur) : `cargo test --workspace -q --no-fail-fast` ; `cargo test -p harmonium --features
odin` ; `cargo test -p harmonium_bevy` ; `cargo check -p harmonium_studio` ; `harmonium_determinism/scripts/run.sh`
(natif = wasm) ; `cargo +nightly fmt --all --check` ; clippy sans avertissement nouveau. Profils autres que
`gmd_afrocuban` identiques à `main` (dumps).

Observable :

- `ForceSessionVariantNamed { group: "sous_style", name: "bolero" }` sur 16 graines : tempo dans 68–92, aucun
  kit ni énergie interdits par la condition, snapshots publiant `session` avec `sous_style = bolero`.
- `ForceSessionVariantNamed { group: "clave", name: "deux_trois" }` : toutes les phrases de comping et de
  batterie à côté de clave commencent sur le côté « deux » aux mesures impaires de l'air, quelle que soit la graine.
- Labo : distance de chaque sous-style à sa référence (L1) inférieure à sa distance au `son` actuel ; tableau
  dans ce dossier.
- Écoute de William dans le studio avant de déclarer le pilote fini (liens `harmonium://open?profile=gmd_afrocuban&seed=<n>`).

## État

Mis à jour par I1 (2026-12-06), puis par I2 (2026-12-12). Branche d'intégration moteur : `feat/021-sous-styles` (M1, P1, Q1/Q2, N1 fusionnés ;
`TUNING_VERSION` 37, une seule rupture pour la phase, cf. D7) ; rien n'est poussé ni fusionné dans `main`.

| Tâche | État |
|---|---|
| M1 | livrée (`m1-moteur.md`), sur `feat/021-sous-styles` |
| L1 | livrée côté labo (références afro-cubaines par sous-style, branche `wquintal/021-l1-afrocubain`, fusionnée dans le `main` du labo) |
| L2 | livrée côté labo (banque agrandie et classée, fusionnée dans le `main` du labo) |
| L3 | livrée côté labo (distance par style, accord de puissance lu ; fusionnée dans le `main` du labo) |
| P1 | livrée et fusionnée dans la branche d'intégration, `TUNING_VERSION` 37 (cf. D7) ; compte rendu `p1-afrocubain.md` ; **écoute de William en attente** |
| Q1/Q2 | livrées et fusionnées (douze profils, données seulement), `TUNING_VERSION` 37 ; compte rendu `q1-corrections.md` ; écoute en attente |
| N1 | livrée et fusionnée : profil `gmd_country`, mis sur le schéma 021 par I1 (`exposed`, `when`) ; compte rendu `n1-country.md` ; écoute en attente |
| T1 | côté training : branche `feat/021-sous-styles` de `harmonium_training` (sélecteur « Variante », groupes exposés, grille iReal → profil et variante ; dernier commit `a4a2261`, `make quality` vert d'après son compte rendu), non fusionnée dans `master` ; ne couvre pas `gmd_country` ni les clés i18n de ses sous-styles |
| I1 | livrée : fusions, `gmd_country` sur le schéma 021, distance avant/après (`i1-integration.md`), acceptation complète |
| P2 | livrée, `main` (PR #38) : percussion latine du `son` et du `songo` ; compte rendu `p2-percussions-latines.md` |
| P3 | livrée, `main` (PR #39) : mambo ; compte rendu `p3-mambo.md` |
| P4 | livrée, `main` (PR #40) : `train_beat` de `gmd_country` ; compte rendu `p4-train-beat.md` (la grosse caisse du `train_beat` est reprise par R2) |
| H1 | livrée côté labo (`references/styles/harmonie/`, mesures de l'harmonie par style) |
| H2 | livrée, `main` (PR #42) : banques de boucles d'accords étiquetées, `gmd_afrocuban` ; compte rendu `h2-harmonie.md` |
| S1 | livrée, `main` (PR #43) : sélecteurs de variantes exposées dans le studio (barre du haut) |
| R1 | livrée côté labo : la mesure de batterie lit la grosse caisse General MIDI 35 et le tom 41 |
| L5 | livrée côté labo : référence « Train Beat » droite (`country_train_beat_straight`) |
| R2 | livrée, intégrée par I2 (PR #49) : reprises de la batterie de `gmd_country` et de `gmd_afrocuban` ; compte rendu `r2-reprises-batterie.md` |
| G1 | livrée, intégrée par I2 (PR #45) : harmonie de `gmd_funk` et `gmd_blues_shuffle`, groupe `grille` ; compte rendu `g1-harmonie-funk-blues.md` |
| G2 | livrée, intégrée par I2 (PR #47) : sous-styles de la bossa (`bossa`, `slow_bossa`) ; compte rendu `g2-bossa.md` |
| G3 | livrée, intégrée par I2 (PR #46) : sous-styles du swing (`slow`, `medium`, `medium_up`, `up_tempo`) ; compte rendu `g3-swing.md` |
| G4 | livrée, intégrée par I2 (PR #44) : sous-styles du reggae (`one_drop`, `rockers`, `steppers`) ; compte rendu `g4-reggae.md` |
| I2 | livrée : fusion de G1–G4 et R2 dans `main` en une rupture (`TUNING_VERSION` 47), champ de variante `updated` et dates du style et des sous-styles dans le studio ; compte rendu `i2-integration-lot1.md`. **Écoute de William en attente** pour tout le lot |
