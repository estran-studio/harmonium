# E18 — Énergie et Batterie s'entendent sur les 32 profils (demande de training, spec 018 « Façonner l'accompagnement »)

`TUNING_VERSION` 36. Test de contrat : `harmonium_host/tests/energie_batterie_contract_tests.rs` (32 profils
distribués, 5 graines, accompagnement seul, pistes entrées dès la mesure 1). Mesures de départ : `mesures-energie.md`
de training (moteur `7651fba`).

## 1. Énergie : la vélocité ne baisse jamais

**Cause.** Sur 14 profils (les 9 traditionnels, `isaac_*`, `nt_desert`) la courbe `chords_velocity` de
`dynamics.toml` retombait au-delà de la Normale (`[[0,0.65],[0.5,1.0],[1.0,0.80]]`, écrite pour que le violon mène).
Les accords étaient donc plus doux à 1,0 qu'à 0,5–0,75 (reel québécois : 72 → 61). Rien ne l'interdisait.

**Correction.**
- Données : `chords_velocity` finit à **1,10** sur ces 14 profils (jamais plus doux que la Normale ; le violon reste
  devant : mélodie ×1,35 contre accords ×1,10). Un plateau à 1,0 ne suffisait pas : la vélocité moyenne par attaque
  des accords reculait quand même de 1 à 2 unités entre 0,75 et 1,0, à cause des attaques de comping plus
  nombreuses et plus douces.
- Code : `StyleDynamics::validate` refuse une courbe `melody_velocity`, `chords_velocity`, `bass_velocity` ou
  `percussion_velocity` qui décroît. Un profil futur ne peut plus réintroduire le défaut (aucun nom de style dans le code).

**Contrat testé.** Par profil et par piste présente, sur les cinq crans (0 · 0,25 · 0,5 · 0,75 · 1) : vélocité
moyenne par attaque (accords, basse) et crête par mesure (batterie) non décroissantes, à 1 unité MIDI près (moyenne
des graines) ; Intense plus fort que Très calme sur chaque piste. La batterie se mesure à la crête : un cran de
densité de plus ajoute des coups fantômes doux qui baissent la moyenne sans adoucir le jeu (`gmd_latin_brazilian_bossa`,
76,9 → 72,2 de moyenne entre 0,75 et 1,0).

## 2. Batterie : le cadran s'entend dans les deux mesures

**Ce n'était pas une latence de planification.** Le niveau de batterie est lu à chaque mesure recomposée
(`invalidate_future` recompose les mesures à venir). Les cas lents de training (`gmd_hiphop` 6, `gmd_blues_shuffle` 5,
`gmd_dance_disco` 4, `gmd_afrobeat` 3) avaient deux causes de contenu, vérifiées en rejouant la séance dès la mesure 1
au cran 1 puis au cran 2 (mesures identiques aux deux crans, sans aucune commande en lecture) :

1. **Les niveaux 1 et 2 rendaient des mesures identiques.** Le niveau 2 d'un pattern GMD ne diffère du niveau 1 que
   par des coups probabilistes de faible fréquence (`probability = 0.08…0.35`) ; sur certaines graines aucun ne
   tombait pendant 6 à 8 mesures (hip-hop, graine 42 : mesures 2 à 8 identiques aux deux niveaux).
2. **L'arc imposait le niveau.** `percussion_density` d'une variante d'arc ou de session **remplaçait** le niveau de
   l'hôte : `gmd_rock` n'entendait pas le cadran pendant son exposition et sa retombée.

**Correction** (`harmonium_core/src/compose/generator.rs`, `percussion.rs`).
- `audible_percussion_bar` : un niveau `d ≥ 1` dont la mesure est rendue à l'identique de celle du niveau `d − 1`
  (comparée sur les voix qui sonnent) fait sonner le coup probabiliste muet le plus probable de son pattern
  (`percussion_notes_with_extra` ; le premier à égalité). Déterministe : fonction du pattern et de la graine de la
  mesure, sans état, natif = wasm. Un niveau qui diffère déjà n'est pas touché.
- `shifted_percussion_level` : le niveau de l'arc ou de la session est **décalé** du réglage de l'hôte
  (`arc + hôte − NEUTRAL_PERCUSSION_DENSITY`, borné à `0..=2`). Au réglage neutre (1, le défaut) le niveau de l'arc
  est inchangé.

**Contrat testé.** 32 profils × 5 graines × les six couples de crans (0, 1, 2 deux à deux) : quand les séances
recommencées aux deux crans diffèrent dans la fenêtre observée, la commande donnée à la mesure 3 change la batterie
au plus **2 mesures** après celle sous la tête (mesuré : 1, ou 2 à un changement d'étape de l'arc) ; Légère et
Chargée ne sonnent jamais pareil, sur aucune graine ; les quatre profils sans percussion ne changent rien.

**Limite qui reste (données, pas latence).** Deux crans voisins peuvent se confondre là où l'arc ou les courbes
`percussion_intensity` / `density_percussion` ramènent déjà « Normale » au niveau 0 (exposition de
`gmd_latin_brazilian_baiao`, `gmd_latin_brazilian_samba`, `gmd_hiphop`, `gmd_pop`… : Légère ≡ Normale sur ces mesures) :
trois crans, deux niveaux disponibles sous 0. Le front affiche ces crans comme identiques ; le test ne les exige pas
distincts.

## Ce que training reprend

- Seuils de SC-002 : accords et basse sont désormais monotones ; la liste « sans effet » de Batterie (quatre styles
  sans percussion) est inchangée.
- SC-003 : le plafond de 2 mesures tient pour tous les couples de crans où la commande change le rendu ; l'ancien
  pire cas (6) disparaît. Les commandes qui ne changent rien (crans confondus ci-dessus) restent sans effet.
