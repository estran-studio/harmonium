# M1 — Moteur : groupes exposés, couplage `when`, clave de variante

**Statut** : terminée le 2026-12-06 (branche `feat/021-sous-styles`). Plan : [`plan.md`](plan.md) (D2, D3, D4).
Documentation de schéma : `profiles/README.md`, « Sous-styles : groupes exposés, couplage et clave de variante ».

## Ce qui est livré

| Décision | Livré | Où |
|---|---|---|
| D2 | `[session] exposed = ["groupe", …]` : groupes existants, sans doublon ; chaque variante d'un groupe exposé a un nom non vide et unique dans le groupe. Public et sérialisé ; **rien d'autre ne le lit dans le moteur** | `ProfileSession::exposed`, `validate_exposed` (`session.rs`) |
| D3 | `when = { groupe = ["nom", …] }` sur une variante : tirable seulement si chaque groupe cité (précédent) a retenu l'un des noms. Le tirage d'un groupe filtre ses variantes tirables selon les variantes déjà retenues (tirées ou imposées), poids conservés, somme en `u64`, flux du groupe inchangé. Une variante imposée l'emporte même hors condition | `SessionVariant::when`, `ProfileSession::permits`, `draw_forced`, `validate_when` |
| D4 | `clave = "three_two" \| "two_three" \| "either"` sur une variante : exige `[clave]`, revendiquée (un seul groupe), remplace `[clave].direction` pour la session dans le comping, la batterie et le cadre des phrases | `SessionVariant::clave`, `SessionDraw::clave()`, `TuneGenerator::session_clave` (`generator.rs`) |

La clave n'est lue qu'au moment de composer la mesure (jamais dans le callback audio). Aucun profil
distribué n'est modifié ; `TUNING_VERSION` n'est pas touché (P1 prend 36).

## API ajoutée

Rust (`harmonium_core::compose`) :

- `ProfileSession.exposed: Vec<String>` (champ public, `#[serde(default, skip_serializing_if = "Vec::is_empty")]`) ;
- `SessionVariant.when: BTreeMap<String, Vec<String>>` et `SessionVariant.clave: Option<ClaveDirection>` ;
  `SessionVariant::default()` les laisse vides ;
- `SessionDraw::clave() -> Option<ClaveDirection>` : sens de clave de la variante tirée ;
- `MAX_WHEN_COMBINATIONS = 1024` (`compose::session`) ;
- inchangés : `force_session_variant`, `force_session_variant_named`, `ForceSessionVariant*`,
  `DrawnVariant` (les snapshots publient toujours `session` : `group`, `index`, `name`).

TOML (section `[session]`, ou `session.toml` via `[files]`) :

- `exposed = ["sous_style", "clave"]` (racine de la section) ;
- `[[variants]] when = { sous_style = ["bolero", "son"], tempo = ["lent"] }` (ET entre groupes, OU entre noms) ;
- `[[variants]] clave = "three_two" | "two_three" | "either"`.

## Validation (chemins d'erreur)

| Cas refusé | Chemin |
|---|---|
| `exposed` : groupe inconnu, doublon | `session.exposed[i]` |
| groupe exposé : nom vide ou dupliqué | `session.variants[v].name` (le message cite `session.exposed[i]`) |
| `when` : groupe inconnu, groupe suivant ou propre groupe, liste vide, nom inconnu | `session.variants[v].when.<groupe>` |
| combinaison des groupes cités sans variante tirable ; produit > 1 024 | `session.variants[v].when` (première variante conditionnelle du groupe ; le message donne la combinaison) |
| `clave` sans `[clave]` | `session.variants[v].clave` |
| `clave` réglée par deux groupes | `session.variants[v].clave` (« déjà réglé par le groupe … ») |

## Décisions prises en l'absence du propriétaire

1. **Couverture par variante, pas par nom.** La vérification « au moins une variante tirable » parcourt
   toutes les variantes (indices) des groupes cités, pas seulement celles qu'un tirage libre atteint :
   une imposition de l'hôte peut atteindre n'importe laquelle. Un auteur qui conditionne un groupe
   doit donc prévoir une variante sans `when` (ou des conditions qui couvrent tout), comme `energie.normale`
   dans la fixture. Plus strict que la lettre de D3, plus sûr pour l'hôte : une imposition ne peut
   jamais laisser un groupe dépendant vide.
2. **Borne du produit : 1 024** combinaisons par groupe (≤ 64 variantes et 16 groupes au total).
3. **`when` avec liste vide refusé** (la variante ne serait jamais tirable). Hors groupe exposé, les
   noms de variantes peuvent rester vides ou dupliqués : un `when` désigne alors toutes les variantes
   portant ce nom.
4. **Erreur de nom dans un groupe exposé** portée par `session.variants[v].name` (chemin le plus précis),
   `session.exposed[i]` pour les erreurs de la liste elle-même.
5. **Repli défensif** dans `draw_forced` : si aucune variante n'est tirable (impossible sur un profil
   validé), le groupe se tire parmi toutes ses variantes au lieu de paniquer.
6. Pas de changement du REPL `harmonium_cli` : il ne liste pas les variantes (la commande
   `variant <groupe> <indice|nom>` impose déjà par nom, hors condition).
7. Les imposer-puis-dépendants : imposer un groupe ne déplace aucun autre tirage, **sauf** ceux des
   groupes dont un `when` cite le groupe imposé (leur sous-ensemble tirable change).

## Tests de contrat

Fixture `tests/fixtures/profiles/grille_sous_styles/` (grille 4/4 de `grille_clave`, cinq groupes :
`sous_style`, `tempo`, `energie`, `kit`, `clave`) ; `harmonium_core/tests/sous_styles_tests.rs` :

- (a) condition respectée sur 32 graines, tempo dans la plage du groupe, couples permis tous observés ;
- (b) imposition d'un groupe exposé (`bolero`, `mambo`) : dépendants conformes, variété conservée ;
- (c) imposition hors condition acceptée, dépendants retirés pour la combinaison imposée ;
- (d) refus au chargement : groupe cité après / propre / inconnu, nom inconnu, liste vide,
  combinaison sans variante tirable, produit trop grand, `exposed` inconnu / doublon, nom vide ou
  dupliqué, `clave` sans `[clave]`, `clave` par deux groupes ;
- (e) clave imposée : côté du comping et des claves de batterie conforme sur 48 mesures et 32 graines,
  `either` témoin (les deux sens sortent) ; `[clave].direction` reste celui d'une session sans variante de clave ;
- (f) seek et rejeu déterministes, sans et avec imposition.

## Pour P1 et T1

- P1 : déclarer `exposed` et les `when` dans `profiles/gmd_afrocuban/session.toml` ; le groupe
  conditionnel doit avoir une variante couvrant chaque combinaison (cf. décision 1) ; `TUNING_VERSION` 36.
- T1 : lire `StyleProfile.session.exposed`, puis les `name` des variantes de ces groupes
  (`session.variants` filtrées par `group`) ; imposer par `ForceSessionVariantNamed { group, name }` ;
  un groupe exposé dépendant d'un autre s'impose seul sans erreur, imposer le groupe cité d'abord
  garde la combinaison cohérente.

## Fusion avec E19 : changer une variante à chaud et `when` (I2, 2026-12-07)

E19 (`main`, PR #34) change une variante à la frontière de chorus (`ForceSessionVariantNamedAtBoundary`,
`RedrawSessionVariants`) en repartant du tirage en vigueur, **tous groupes figés** : un dépendant par `when`
aurait gardé une variante devenue hors condition. Décision : le modèle de `ForceSessionVariant*`.

| Cas | Règle |
|---|---|
| changement nommé (`draw_with`) | la variante nommée l'emporte, même hors condition ; les groupes dont un `when` cite le groupe changé, **de proche en proche**, se retirent depuis la graine parmi leurs variantes tirables (comme un rejeu depuis la mesure 1) ; les groupes déjà imposés par l'hôte (`forced_variants`) gardent la leur ; tout le reste tient |
| groupe dont dépend un groupe lié au tempo, à la tonalité, à l'arc ou à Odin | **refusé** (message : le groupe conditionne `<dépendant>` qui règle `<quoi>`), car le retrait déplacerait ce champ : `sous_style` de `gmd_afrocuban` et de `gmd_country` ne se change qu'avec `ForceSessionVariantNamed`, depuis la mesure 1 ; `clave`, `kit`, `energie`, `voicing`… se changent à chaud |
| nouveau tirage (`redraw`) | groupes parcourus dans l'ordre : un groupe retiré ne prend qu'une variante **permise par son `when`** avec les variantes déjà retenues dans ce tirage ; un groupe de `keep_groups` garde sa variante (comme une imposition, même si elle sort de sa condition) ; un groupe cité par un groupe lié au temps n'est pas retiré |
| clave de variante | lue à chaque mesure composée (`session_clave`, tirage en vigueur à la mesure) : un changement à chaud de ce groupe prend effet à la frontière de chorus |

Code : `ProfileSession::{dependents_of, hot_swap_pin, check_hot_swap, draw_with(…, imposed), redraw}` (`session.rs`),
`TuneGenerator::session_clave` sur `session()` (`generator.rs`). Tests : `harmonium_core/tests/sous_styles_tests.rs`
(changement à chaud d'un groupe conditionné, refus du groupe lié au tempo, tirage qui respecte les `when`).
