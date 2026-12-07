# E19 — Variantes d'habillage à chaud

Demande d'origine : `harmonium_training/specs/018-config/spec.md`, § E19. Branche
`feat/e19-variante-a-chaud`, partie de `main` à `7651fba`. Aucune note générée ne change pour une
graine et des commandes données : pas de bump de `TUNING_VERSION`, aucun golden régénéré.

## Constat

`ForceSessionVariant[Named]` et `ClearSessionVariants` remettent `session` à `None` et la séance
rejoue depuis la mesure 1 (`restart_session`). Training ne pouvait donc proposer le choix d'un
instrument qu'à l'arrêt.

## Décision : deux commandes, des époques de session

| Commande | Effet |
|---|---|
| `ForceSessionVariantNamedAtBoundary { group, name }` | la variante nommée du groupe, à la frontière |
| `RedrawSessionVariants { keep_groups }` | tirage au hasard des groupes hors `keep_groups`, à la frontière |

Deux commandes plutôt qu'une `ApplySessionVariantAtBoundary { group, name: Option }` : « Nouvelle
variante » doit retirer **tous** les groupes non choisis d'un coup (un seul recomposage, une seule
frontière, aucune course entre N commandes) ; le choix d'un instrument vise un groupe.

* **Frontière** (`TuneGenerator::session_boundary_after`) : première mesure après la tête de lecture
  qui ouvre un chorus (une passe de la forme) ou un air (intro comprise). Pour un air pas encore
  composé, la mesure suivante ou le début de l'air s'il est plus loin.
* **Époques** (`TuneGenerator::session_epochs`) : liste `(mesure de départ, tirage complet)`. Le
  générateur lit le tirage en vigueur à la mesure qu'il compose (`session_at(bar)`, tempo, swing,
  instruments, voicings, registres, tags, arc, énergie) ; le premier élément est une copie du tirage
  de la graine, de sorte que le seek (`reset_to_initial`, qui redessine le tirage de base avec la RNG)
  revoit les mesures d'avant le changement avec les variantes d'avant. Une époque garde la **graine de
  session** : tempo de plage, flux d'arc et tirages des autres groupes ne bougent pas.
* **Hôte** (`MusicComposer::recompose_from`) : `timeline.invalidate_from(frontière)`, writehead ramené
  à la frontière, `bump_epoch` (les boîtes postées sont périmées, `DropFrom` transmis par `publish`).
  Contrairement à `invalidate_future`, le générateur garde ses airs : mélodie, harmonie et graines
  inchangées, RNG qui n'avance pas.

## Couplages

Un groupe dont **une** variante règle `bpm`, `tonality`, `arc` ou des zones `odin` ne se change pas à
chaud : tempo et tonalité sont ceux de la ligne du temps, l'arc suit la forme, les presets Odin sont
envoyés au callback hors mesure (`send_odin`), pas à la frontière. La commande nommée le **refuse**
(`hot_swap_blocker`, message qui nomme la cause et renvoie à `ForceSessionVariantNamed`) ; le tirage
au hasard ne le retire jamais. Le test porte sur le groupe entier, pas sur la variante en vigueur. La
liste de noms de l'issue (`comping`, `basse`, `kit`…) n'est pas dans le code : seul le contenu des
variantes décide.

Un groupe retiré change toujours de variante (le tirage exclut celle en vigueur, pondéré par les
poids des autres) ; un groupe d'une seule variante est laissé tel quel.

## Refus (rien n'est changé)

Groupe ou nom inconnu ; groupe couplé ; groupe inconnu dans `keep_groups` ; aucun groupe à retirer ;
profil sans variantes ; aucune mesure encore composée (les variantes ne sont tirées qu'à la première).

## Persistance

* Choix nommé : reste imposé aux prochaines graines (`forced_variants`), comme `ForceSessionVariantNamed`.
* Tirage au hasard : non imposé ; une nouvelle graine, `Reset`, `NewMelody` oublient les époques.
* `SetStyleProfile` d'un autre profil, `ClearSessionVariants`, `ForceSessionVariant[Named]` les effacent.
* Un changement plus proche remplace les époques prévues plus loin ; à la même frontière, les
  changements se cumulent (le suivant part du tirage en vigueur).

## Tests (contrat)

`harmonium_core/tests/session_hot_swap_tests.rs` (générateur) et
`harmonium_host/tests/session_hot_swap_tests.rs` (compositeur) : programme du comping changé
exactement à la frontière, mesures d'avant identiques (snapshots JSON), notes, tempo, tonalité,
accords et position du reste identiques à la séance sans commande, aucune mesure d'avant la frontière
recomposée (les boîtes d'avant la tête de frontière sont reposées à l'identique sous la nouvelle époque, comme
après `invalidate_future`), `DropFrom` à la frontière, seek qui rejoue le changement, refus (tempo,
tonalité, arc, Odin, noms, départ, profil sans variantes), tirage au hasard (groupes gardés,
déterministe, toujours une autre variante), cumul, persistance.
`RTCheckAllocator` : rien de nouveau dans le callback (tout passe par le thread principal).

## Pour training

Envoyer la commande ; l'effet se lit dans les `MeasureSnapshot` (`instruments`, `session`) à partir de
la frontière : les snapshots des mesures composées d'avance au-delà de la frontière sont remplacés
(même index, nouveau contenu). La mesure de frontière n'est pas renvoyée par la commande.
