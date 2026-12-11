# 021/H2 : grilles qui bougent, banques de boucles par sous-style

Tâche H2 de la phase 021 (moteur et données de `gmd_afrocuban`). Branche `feat/021-harmonie`, base `main` `04e1a5f`, `TUNING_VERSION` **41** (40 est réservé à la PR du train beat). Mesures : H1 (`harmonium_lab references/styles/harmonie/`, commit `3f31572`).

## Le problème

`gmd_afrocuban` tirait **une** boucle de seize mesures par air, **la même pour les cinq sous-styles**, rejouée à chaque chorus : 4 à 6 accords distincts sur 48 mesures, une chance sur six d'un seul accord `I7` pendant seize mesures. Un morceau a pourtant un *cuerpo* (la grille bouge) puis un *montuno* ; le bolero et le cha-cha sont des chansons (dominantes secondaires, `iv` mineur). Mesuré par H1 sur le moteur de `main` : 0,5 changement d'accord par mesure, 3 accords distincts sur 16 mesures, **56 % de pièces tout-vamp**, **identiques pour les cinq sous-styles**.

## Mécanisme moteur (générique, aucun nom de style)

Même mécanisme que `bass` (motifs étiquetés, plan tiré par chorus), réutilisé tel quel ; pas de second mécanisme.

| Élément | Comportement |
|---|---|
| `tag = "…"` sur une boucle de `harmony.parts.<partie>.loops[]` et `generated[]` | nomme une banque ; texte non vide |
| `harmony = [{ tag, weight }]` dans une variante de session | étiquettes de repli ; revendiqué (`claims`) : deux groupes ne règlent jamais `harmony` |
| `harmony = [{ tag, weight }]` dans une variante d'arc | passe devant celui de la session, comme `comping`, `percussion`, `bass` |
| Tirage | sous des étiquettes en vigueur, **chaque chorus tire sa boucle** parmi celles de la partie dont l'étiquette est nommée (poids de la boucle × poids de l'étiquette ; boucles du mode de l'air d'abord) ; flux ChaCha8 dérivé de la graine de l'air, du numéro du chorus de l'air et de la partie : seek et rejeu identiques |
| Sans étiquettes en vigueur | flux et dumps **identiques bit pour bit** (`tag` seul sur une boucle ne change rien ; vérifié par test et par la goldenfile D2) |
| Partie sans boucle étiquetée (pédale, grille de l'hôte) | garde le tirage de l'air ; les étiquettes y sont ignorées |
| Étiquette inconnue | refusée avec son chemin (`session.variants[i].harmony[k].tag`, `arc.stages[i].variants[j].harmony[k].tag`) **si au moins une boucle du profil est étiquetée** |

Code : `style_profile.rs` (`tag`, `loop_tags`), `models/chord_loop.rs` (`LoopHarmony::chords_for_bar(bar, tags)`, tirage par chorus, boucles générées étiquetées pré-générées une fois par air), `compose/session.rs` et `compose/arc.rs` (champ, revendication, base de session, validation), `compose/generator.rs` (`harmony_tags` : chorus d'arc, à défaut session, lu comme `bass_plan_for`). Tests de contrat : `harmonium_core/tests/harmony_tags_tests.rs` (9 tests : restriction par la session, arc devant la session, poids et boucle générée, rejeu et seek, flux identique sans étiquettes, refus avec chemin, un champ un groupe, grille de l'utilisateur prioritaire, partie sans banque).

### Décisions conservatrices (propriétaire absent)

1. **Grille de l'utilisateur (training)** : training remplace `harmony.parts` par une boucle **sans** `tag` et garde `[session]` / `[arc]`. Une grille sans étiquette n'est jamais choisie par une étiquette : elle joue à chaque chorus, **toujours prioritaire**. Pour que `p.validate()` de training ne refuse pas les étiquettes d'harmonie de la session devenues sans objet, la validation ne vérifie leur existence **que si une boucle du profil est étiquetée** ; sans aucune boucle étiquetée, elles sont sans effet. Une faute de frappe est donc encore refusée dans un profil distribué, et un profil copié sous grille reste valide. Testé (`la_grille_de_l_utilisateur_reste_prioritaire…`, et sur `gmd_afrocuban` sous chacun des cinq sous-styles).
2. **Changement à chaud** : la variante d'un groupe qui règle `harmony` s'applique, comme `bass`, à partir de la mesure où son `SessionDraw` entre en vigueur (frontière de chorus) ; la boucle suit donc le sous-style. La mesure d'approche (`next_chord`) de la dernière mesure d'un chorus lit encore la session de la mesure courante : écart d'un cycle, sans effet sur la grille jouée.
3. **Un tirage par chorus peut retomber sur la même boucle** (pas d'anti-répétition) : la probabilité de changer est `1 − Σ poids²` (≈ 0,8 pour le son). Ajouter une exclusion de la boucle précédente demanderait un tirage dépendant du chorus précédent (seek en O(chorus)) : non fait.
4. **`TUNING_VERSION` 41** : seul `gmd_afrocuban` change ; `profile_d2_main.json` ne change que par sa ligne `source` (notes identiques).

## Données `gmd_afrocuban`

Banques proposées par H1 (`propositions.json`, poids en centièmes), écrites par `specs/021-sous-styles/p1/construire.py` (bloc `# p1:début harmonie`), étiquette = nom du sous-style, `harmony = [{ tag }]` dans la variante `sous_style` de `session.toml`.

| Sous-style | Boucles | Formes | Mineur (poids) |
|---|---:|---|---:|
| son | 6 | cuerpo (0,52), cuerpo + montuno (0,34), montuno (0,14) | 0,40 |
| bolero | 4 | chansons de seize mesures (`V7→I`, `IIm7→V7→I`, `I→I7→IV`, dominantes secondaires, `IVm`) | 0,25 |
| cha_cha | 5 | cuerpo, cuerpo + montuno, montuno dorien `Im–IV7` | 0,40 |
| mambo | 6 | cuerpo, cuerpo + montuno, montuno `Im–bVII` / `I–IV` | 0,45 |
| songo | = son | aucune source d'harmonie | 0,40 |

Mesuré (Chordonomicon : bolero 1 518 + 612, son cubano 39, salsa 269 en proxy, mambo 31, cha-cha 7, événements d'accord sans durée ; MIDI d'amateurs à accords inférés, biaisés) : parts de mineur, suites d'accords, accords distincts, dominantes secondaires, vamp. **Règle de métier** (aucune source ne donne la durée d'un accord ni la forme) : un accord par mesure, deux aux cadences, la forme cuerpo / montuno et ses poids, la banque majeure du cha-cha, la banque du songo. Détail et marquage `[INFERENCE]` : README de H1 § 5.

## Mesures : harmonie, moteur ↔ référence

Écart moyen d'harmonie du moteur à la référence (`harmony_report`, H1 : |moteur − référence| / échelle, plafonné à 4 ; 16 graines × 48 mesures, sous-style imposé) :

| Sous-style | `main` (TUNING 39) | cette PR (TUNING 41) |
|---|---:|---:|
| son | 2,90 | **1,81** |
| bolero | 2,66 | **1,43** |
| cha_cha | 2,54 | **0,91** |
| mambo | 2,30 | **0,76** |

Le songo n'a pas de référence. Détail (accords distincts sur 16 mesures, part de vamp, dominantes secondaires, suites d'accords) : sortie de `harmony_report engine` sur ce moteur.

| Mesure du moteur | main (les cinq sous-styles) | bolero | son | cha_cha | mambo |
|---|---:|---:|---:|---:|---:|
| changements d'accord par mesure | 0,50 | 0,98 | 0,96 | 0,93 | 0,95 |
| accords distincts sur 16 mesures | 3 | 7 | 4,7 | 5,3 | 4 |
| fenêtres de 8 mesures en vamp | 0,56 | 0,00 | 0,08 | 0,19 | 0,31 |
| dominantes secondaires | 0,00 | 0,08 | 0,04 | 0,06 | 0,03 |

Limite de la mesure : une pièce de 48 mesures est trois chorus tirés dans la banque ; l'estimateur de tonique lit la pièce entière, d'où une part de pièces « mineures » (0,00 pour le son et le bolero) plus basse que la part de poids mineurs écrite (0,40 et 0,25) : un chorus mineur parmi trois majeurs est lu majeur.

## Acceptation (`make style-check PROFILE=gmd_afrocuban ALL_EXPOSED=1`, labo `main` + H1)

**PASSE** (candidat `5f8b06e`, TUNING 41 ; base `main` `04e1a5f`, TUNING 39 ; L3 16 graines × 48 mesures, grille du profil et grille de l'utilisateur ; L4 16 graines × 32 mesures). Aucune couche L3 n'augmente de plus de 0,05 (maximum : +0,020, basse du profil sans variante) ; la grille de l'utilisateur est **identique à 0,000 près partout** (la banque ne la touche pas). Le comping, qui lit les accords, se rapproche de la référence :

| Sous-style (grille du profil) | basse | comping | batterie | mise en place |
|---|---:|---:|---:|---:|
| sans variante | +0,020 | **−0,115** | 0 | 0 |
| bolero | +0,011 | **−0,089** | 0 | −0,004 |
| cha_cha | +0,002 | **−0,118** | 0 | 0 |
| mambo | −0,008 | **−0,117** | 0 | 0 |
| son | −0,016 | **−0,198** | 0 | 0 |
| songo | −0,055 | **−0,168** | 0 | 0 |

Juge L4 (P(cible) moyenne, avant → après) : `son` 6,7 % → **16,1 %** (limite → passe) ; `cha_cha` 10,7 % → 12,9 %, `bolero` 0,4 % → 0,6 %, `mambo` 0,2 % → 0,1 %, `songo` 2,8 % → 4,4 % : **non concluant** pour ces quatre (le modèle ne reconnaît pas le style rendu sous ce timbre, y compris les références ; AUC 0,56 pour le songo), donc ne bloque pas. Les autres profils sont inchangés : même flux, `profile_d2_main.json` ne change que par sa ligne `source`.

Rapport complet : `target/style-check/gmd_afrocuban/README.md` du labo (non versionné).

## À écouter

`harmonium://open?profile=<worktree>/profiles/gmd_afrocuban&seed=<n>` puis `variant sous_style bolero` (ou `son`, `cha_cha`, `mambo`, `songo`) : la grille doit changer d'un chorus au suivant (cinq chorus par air) ; les poids de structure (part de montuno) et la banque majeure du cha-cha sont des `[INFERENCE]` de H1 à trancher à l'oreille.
