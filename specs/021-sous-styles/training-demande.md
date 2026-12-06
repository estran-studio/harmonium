# 021 — Demande pour `harmonium_training` : sous-styles

Document pour la session `harmonium_training` (constitution 4.5.0 : aucun code de training dans ce dépôt). Le
moteur livre la phase 021 sur la branche `feat/021-sous-styles` (M1 schéma, P1 pilote `gmd_afrocuban`).

## Ce que le moteur expose

- `StyleProfile.session.exposed: Vec<String>` : groupes de session **destinés à l'utilisateur**. Seule cette
  liste dit qu'un groupe est un choix proposable ; training ne lit toujours aucun nom de groupe pour décider.
- Variantes d'un groupe exposé : `StyleProfile.session.variants` filtrées par `group`, chacune avec un `name`
  non vide et unique dans le groupe (garanti au chargement), un `weight`.
- Imposition : `EngineCommand::ForceSessionVariantNamed { group, name }` (inchangée), rendue par
  `ClearSessionVariants` ; `SetStyleProfile` retire les impositions (à renvoyer après chaque installation,
  comme `SetBpm`, `SetSwing`, mutes et gains dans `install_profile`).
- Couplage (`when`) : une fois le sous-style imposé, les groupes qui en dépendent (tempo, kit, énergie…) ne tirent
  que des variantes compatibles. Le tempo de l'utilisateur (`SetBpm`) l'emporte toujours ; la plage de tempo
  proposée par l'interface doit suivre celle du sous-style (lue dans les variantes `bpm` dont `when` cite ce
  sous-style ; à défaut, `meter.min_bpm..max_bpm`).
- Clave : groupe exposé `clave` du pilote (variantes à côté imposé), même commande.

## Ce qui est demandé à training

1. **Sélecteur « Variante »** dans Préparer, une liste par groupe exposé du style choisi (0, 1 ou 2 listes pour
   le pilote : sous-style, clave), avec « Au hasard » par défaut (aucune imposition, tirage par la graine).
   Libellés i18n EN/FR : `styles.<id>.variants.<groupe>.label` et `styles.<id>.variants.<groupe>.<nom>`,
   test qui vérifie que tout groupe exposé d'un profil distribué a ses clés dans les deux langues.
2. **Mémoriser** le choix avec la séance (comme le mixage et « Mes sons ») ; le renvoyer après tout
   `SetStyleProfile`.
3. **Compatibilité avec `sounds.rs`** : un groupe exposé n'est jamais aussi proposé comme choix de son ;
   `forced_variants` et le sélecteur de variante ne doivent pas imposer deux variantes du même groupe.
4. **Grille iReal → (profil, variantes)** : le champ `style` d'une grille (aujourd'hui `style_hint`, affiché
   seulement) pré-remplit le style et ses variantes, selon la règle de `t1-usage-training.md` § 3 étendue :

| Style iReal | Profil | `sous_style` | `clave` |
|---|---|---|---|
| Son Montuno 2-3 | `gmd_afrocuban` | `son` | deux-trois |
| Son Montuno 3-2, Son | `gmd_afrocuban` | `son` | trois-deux |
| Cha Cha, Cha-Cha-Chá | `gmd_afrocuban` | `cha_cha` | — |
| Bolero | `gmd_afrocuban` | `bolero` | — |
| Mambo | `gmd_afrocuban` | `mambo` | — |
| Songo | `gmd_afrocuban` | `songo` | — |
| Latin, Salsa, Guaracha, Timba | `gmd_afrocuban` | `son` | au hasard |

   Les noms exacts de variantes de clave sont ceux livrés par P1 (lire `profiles/gmd_afrocuban/session.toml`).
   Une variante absente du profil installé (version de moteur plus ancienne) : ignorée, jamais d'erreur bloquante.

## Acceptation côté training

`make quality` vert ; test : imposer `sous_style = bolero` puis jouer 8 mesures donne des snapshots dont
`session` publie `sous_style/bolero` ; le tempo de l'utilisateur est conservé ; changement de style : la
variante d'un autre style n'est jamais envoyée.
