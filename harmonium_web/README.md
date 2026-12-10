# harmonium_web

Le moteur au service d'un jeu web (phase 013, « le jeu est maître du temps »). Aucun flux cpal :
un hôte détaché compose, le playback rend des blocs PCM (`Moteur::rendre`) que la page programme
sur son propre `AudioContext` à l'instant du jeu où ils tombent. La musique et le temps jugé par le
jeu sont donc les mêmes échantillons, ancrés au même temps ; il n'y a pas de suivi à corriger.

- `Moteur::theme(profil, graine, secondes_par_pulsation, émotions)` : repart de la mesure 1 ; le
  premier bloc rendu en est le premier temps. Le tempo est celui du jeu (calculé comme
  `ExternalClock::tempo_for`).
- `Moteur::emotions` : appliquées à la mesure suivante ; **différées** pendant la dernière
  pulsation d'une mesure (invalider l'avenir au dernier pas, avec la mesure suivante encore dans
  l'anneau, la rend périmée sans que le compositeur la republie : le moteur se figeait environ une
  fois sur vingt changements). Garde-fou : `Moteur::relances()` compte les replacements (0 en marche
  normale).
- `harmonium_web/tests/horloge.rs` : 5 minutes par profil, pulsations à `n × période` à 0,01 ms.
- `examples/rendre.rs` : un thème hors ligne en WAV, avec le même `Moteur` que la page.

## Paquet navigateur

```sh
make web/build    # wasm-pack → harmonium_web/pkg : harmonium_web.js, harmonium_web_bg.wasm
```

Classe `Musique` (`src/web.rs`) : `new(banque, percussion, cadence)`, `theme`, `emotions`,
`pulsation`, `rendre(frames)` (L puis R, planaire), `rendues`, `mesure`, `debut_pulsation`.
Le `pkg/` historique du checkout principal (`Handle`, `start`) vient d'un ancien crate qui
n'existe plus dans le workspace : ne pas s'y fier.
