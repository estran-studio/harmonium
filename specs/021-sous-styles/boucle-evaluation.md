# Boucle d'évaluation d'un style (adoptée en 021)

Règle de travail pour toute modification d'un profil d'accompagnement. Elle découle de ce qui a fait progresser
la phase 021 (écoute de William, 2026-12-08 : « on a une bonne progression »). Principe V de la constitution :
mesure du labo d'abord, écoute ensuite ; cette page dit comment.

```mermaid
flowchart LR
  R[Référence classée] --> M[Banc symbolique L3]
  R --> J[Juge externe L4]
  M --> A{Règle d'acceptation}
  J --> A
  A -- passe --> E[Écoute de William]
  A -- échoue --> C[Correction en données]
  C --> M
```

## 1. Référence classée

- Corpus par style et par sous-style dans `harmonium_lab/references/styles/*.json` : sources **séparées**, jamais
  sommées ; classement par vote d'étiquettes avec score de confiance (`references/styles/banque.md`).
- Une cible ne vient pas d'une source unique de faible étiquette (XMIDI, PDMX, MidiCaps) : préférer la médiane des
  sources à étiquette fine, ou la variante confiance ≥ 0,90.
- Seules les statistiques entrent au dépôt (principe VII) ; bruts dans le cache, manifestes versionnés.

## 2. Banc symbolique (L3)

- `make styles-distance` applique **les mêmes fonctions de mesure** au corpus et au MIDI du moteur (16 graines ×
  48 mesures, grille du profil et grille utilisateur ; sous-styles par `--force-variant`).
- Avant de corriger un profil sur un écart, se demander si c'est un défaut **du profil ou de la mesure** (021 :
  accord jugé à l'instant brut, accords de puissance non lus, échelle effondrée). Un écart qui tient à la mesure se
  corrige dans le labo, pas dans le profil.

## 3. Juge externe (L4)

- `make judge` / `make judge-report` : classifieur entraîné sur de la musique réelle (MAEST, styles Discogs),
  rendu à timbre égal, calibré contre les références rendues avec la même banque, coupure couche par couche.
- Il voit ce que le banc symbolique ne voit pas (niveaux de mixage, timbres : la couche latine du `son` était
  9–13 dB trop basse et jouait une cymbale à la place d'une cloche).
- Verdict « non concluant » quand les références elles-mêmes ne sont pas reconnues : ne rien conclure.

## 4. Règle d'acceptation

- Chaque changement de données réduit la métrique visée (L3) ou fait monter P(cible) au juge (L4) **sans dégrader
  une autre couche, un autre sous-style ou un autre profil de plus de 0,05** ; sinon on revient.
- Un commit par étape ; tableau avant/après dans le compte rendu de la phase.
- `make style-check` (labo) rejoue L3 et L4 pour un profil et ses sous-styles contre la base de `main` et sort en
  erreur si la règle n'est pas tenue.

## 5. Écoute

- William écoute dans le studio (lien `harmonium://open?profile=<dossier du worktree>&seed=<n>`, `variant …`)
  avant la fusion d'une PR de profil. Les outils réduisent ce qu'il a à écouter ; ils ne le remplacent pas.

## Organisation

- Tâches parallèles, un propriétaire par fichier ; une intégration, une seule rupture `TUNING_VERSION` par PR ;
  CI verte.
- Commits tôt, calculs reprenables (cache sur disque) : une machine qui s'éteint ne perd rien.
