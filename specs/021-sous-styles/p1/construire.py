#!/usr/bin/env python3
"""021/P1 : sous-styles du profil `gmd_afrocuban` (son, cha_cha, bolero, mambo, songo).

Écrit, de façon idempotente, ce que les sous-styles ajoutent au profil distribué :

- `session.toml`        : réécrit en entier (groupes exposés `sous_style` et `clave`, groupes couplés par `when`, arcs) ;
- `profile.toml`        : bornes de tempo, gabarits de basse (étiquette `son` sur les quatre existants), motifs et phrases
                          de comping, gratté (`spread`), entre des marqueurs `# p1:début <nom>` / `# p1:fin <nom>` ;
- `percussion.toml`     : patterns et phrases de batterie par sous-style, étiquettes supplémentaires des relances.

Les valeurs viennent des mesures du labo (`harmonium_lab/references/styles/afrocuban_<sous_style>.json`, lecture seule,
tâche L1) : tempos, motifs x/. de basse et de comping, probabilités par pas du kit, vélocités moyennes. Ce que L1 ne
mesure pas (voicings, cloche, balais, cuivres, figures de percussion latine hors motifs vus) est écrit en règle de métier,
dit comme tel dans les commentaires et le README du profil (principe VII).

    python3 specs/021-sous-styles/p1/construire.py --refs <labo>/references/styles
"""

from __future__ import annotations

import argparse
import json
import re
import statistics
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PROFIL = ROOT / "profiles" / "gmd_afrocuban"
SUBS = ("cha_cha", "bolero", "mambo", "songo")
LEVELS = ("sparse", "medium", "dense")
GRID = "4/4 droit (16 pas)"


# ── Format TOML ──────────────────────────────────────────────────────────────────────────────────────────────────

def scalar(v) -> str:
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, float):
        return f"{v:g}" if v != int(v) else f"{v:.1f}"
    if isinstance(v, str):
        return f'"{v}"'
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(scalar(x) for x in v) + "]"
    return str(v)


def inline(**fields) -> str:
    return "{ " + ", ".join(f"{k} = {scalar(v)}" for k, v in fields.items()) + " }"


def steps(pattern: str) -> list[int]:
    """`x...x.` → [0, 4] : motif x/. d'une mesure de 16 pas."""
    return [i for i, c in enumerate(pattern) if c == "x"]


# ── Basse : gabarits par sous-style (MESURÉS : motifs x/. les plus vus, vélocité moyenne de la source) ─────────────
# (poids, motif x/., [(degré, …)], attaque anticipée au pas 14 jouée comme relance de l'accord suivant ?)
# Les poids suivent la part de mesures non vides qui porte le motif (G2G sauf mention), arrondie ; la vélocité de base est
# la moyenne mesurée de la source (cha-cha 80, bolero 73, mambo 89, songo 86), accentuée sur les temps.
BASS = {
    # `son` : les quatre gabarits de 019 (tumbao anticipé, le un joué), seulement étiquetés `son`. Les mesures de L1 sur le son
    # (G2G : pas 14 à 64 %, le un à 28 % ; IEMP, humain : pas 6 et 12, pas 14 à 12–17 %) se contredisent ; le profil garde
    # l'existant (`son` : « l'existant », plan 021).
    "son": [],
    "cha_cha": [
        (5, "x.....x.x.....x.", ["root", "fifth", "root", "fifth"], False, 80),   # 18 %
        (4, "x...x.x.....x.x.", ["root", "root", "fifth", "root", "fifth"], False, 80),  # 12 %
        (3, "x.....x.x...x...", ["root", "fifth", "root", "fifth"], False, 82),   # 8 % G2G, 25 % archives
        (2, "x.....x.x...x.x.", ["root", "fifth", "root", "fifth", "root"], False, 80),  # 6 %
        (1, "......x.....x.x.", ["root", "fifth", "root"], True, 80),             # 5,7 % : tumbao anticipé
    ],
    "bolero": [
        (7, "x.....x.x...x...", ["root", "fifth", "root", "fifth"], False, 73),   # 38 %
        (3, "x.....x.x.....x.", ["root", "fifth", "root", "fifth"], False, 73),   # 17 %
        (2, "x.....x.x...x.x.", ["root", "fifth", "root", "fifth", "root"], False, 73),  # 9 %
        (1, "x...............", ["root"], False, 72),                              # 3,7 % : la fondamentale tenue
    ],
    "mambo": [
        (3, "x.......x...x...", ["root-1", "fifth", "root"], False, 88),            # 15 %
        (2, "...x..x....x..x.", ["root", "root", "fifth", "root"], True, 90),     # 10 % : tumbao syncopé
        (2, "x.....x.x...x...", ["root-1", "fifth", "root", "fifth"], False, 88),   # 10 %
        (2, "x.....x.....x...", ["root-1", "fifth", "root"], False, 88),            # 9,8 %
        (1, "...x..x.....x.x.", ["root", "fifth", "root", "root"], True, 90),     # 5,9 %
        # Archives MIDI (19 pièces, 1 129 mesures de basse) : tumbao syncopé `x..x..x.x..x..x.` 15,4 %, croches `x.x.x.x.x.x.x.x.` 14,1 %
        (2, "x..x..x.x..x..x.", ["root", "root", "fifth", "root", "root", "fifth"], True, 92),
        (1, "x.x.x.x.x.x.x.x.", ["root", "fifth", "root", "fifth", "root", "root", "fifth", "root"], False, 90),
    ],
    "songo": [
        (4, "......x...x.x.x.", ["root", "fifth", "root", "root"], True, 86),     # 19 %
        (3, "x.....x...x.x.x.", ["root", "fifth", "root", "root", "fifth"], True, 86),  # 12,5 %
        (2, "...xx..x...x..x.", ["root", "root", "fifth", "root", "fifth"], True, 84),  # 10,9 %
        (2, "..x...x.....x...", ["root", "fifth", "root"], False, 86),            # 7,5 %
        (1, "...x...x...x..x.", ["root", "fifth", "root", "root"], True, 84),     # 5,1 %
    ],
}


BASS_HEADER = """# Sous-styles (021, P1) : gabarits de basse par étiquette (`son` : les quatre de 019 ci-dessus ; `cha_cha`, `bolero`, `mambo`,
# `songo` : motifs x/. les plus vus dans les sources de L1, poids = part de mesures, vélocité = moyenne mesurée). Écrits par
# `specs/021-sous-styles/p1/construire.py`. Un gabarit à `pickup` joue l'anticipation du pas 14 (basse de l'accord suivant).
"""
COMPING_HEADER = """  # Sous-styles (021, P1), indices 12 et suivants : trois motifs par niveau (`<sous_style>_sparse`, `_medium`, `_dense`), motifs x/.
  # les plus vus dans les sources de L1 (Groove2Groove, archives MIDI), vélocité de base = moyenne mesurée ; `direction` :
  # arpège du bolero (métier) ; coups probabilistes = notes fantômes (métier).
"""
PERCUSSION_HEADER = """# Sous-styles (021, P1) : patterns et phrases de `cha_cha`, `bolero`, `mambo`, `songo`, indices 36 et suivants. Kit : probabilité par
# pas (médiane des sources directes de L1 ; `songo` : GMD 2, Groove2Groove 1), seuils par densité = réglages de service ; percussion
# latine : figures de L1 (Groove2Groove, GMD) par niveau d'étiquette, deux versions A et B par pattern (la phrase alterne). Écrit
# par `specs/021-sous-styles/p1/construire.py` ; aucune clave dans ces sous-styles (L1 : aucune détectée).
"""


# Accent de la basse par position : (temps 1 et 3, autres temps, croches) ajoutés à la vélocité de base. G2G : écart type des vélocités de la
# basse du mambo 15,1 (archives : 19,9) contre 7,4 pour les gabarits de 019 ; l'écart se règle ici, pas sur la vélocité moyenne (89).
BASS_ACCENT = {"mambo": (12, 2, -12)}


def bass_template(sub: str, weight: int, pattern: str, cycle: list[str], pickup: bool, vel: int) -> str:
    """`pickup` : le pas 14 est joué comme relance de la basse de l'accord suivant (`bar_end`), sinon attaque ordinaire."""
    hits = steps(pattern)
    if pickup and 14 in hits:
        hits.remove(14)
    rhythm = []
    for i, step in enumerate(hits):
        nxt = hits[i + 1] if i + 1 < len(hits) else (14 if pickup else 16)
        duration = max(1, min(round((nxt - step) * 0.85), 5))
        strong, beat, off = BASS_ACCENT.get(sub, (4, 2, -2))
        velocity = vel + (strong if step % 8 == 0 else (off if step % 4 else beat))
        rhythm.append(inline(step=step, duration=duration, velocity=velocity))
    def note(d: str) -> str:
        """`root`, `fifth`, ou avec une octave relative : `root-1`, `fifth+1`."""
        m = re.fullmatch(r"([a-z_]+)([+-]\d)", d)
        return inline(degree=m.group(1), octave=int(m.group(2))) if m else inline(degree=d)

    lines = ["[[accompaniment.bass.templates]]", f"weight = {weight}", f'tag = "{sub}"',
             "rhythm = [" + ", ".join(rhythm) + "]",
             "cycle = [" + ", ".join(note(d) for d in cycle) + "]"]
    if pickup:
        lines.append("pickup = " + inline(lead=2, duration=2, velocity=vel + 6, when="bar_end"))
    return "\n".join(lines)


# ── Comping : motifs par sous-style (MESURÉS : motifs x/. de la source, vélocité moyenne) ─────────────────────────
def motif(tag: str, pattern: str, vel: int, dur: int = 2, accents: dict[int, int] | None = None,
          anticipate: bool = True, ghosts: tuple[int, ...] = (), direction: str | None = None) -> str:
    accents = accents or {}
    hits = []
    pas = steps(pattern)
    for i, step in enumerate(pas):
        nxt = pas[i + 1] if i + 1 < len(pas) else 16
        d = max(1, min(dur, nxt - step))
        fields = dict(step=step, duration=d, velocity=vel + accents.get(step, 0))
        if direction == "arpege":
            fields["direction"] = "down" if step % 4 == 0 else "up"
        if step in ghosts:
            fields["probability"] = 0.6
            fields["velocity"] = max(30, vel - 24)
        if anticipate and step == 14 and i == len(pas) - 1:
            fields["anticipate"] = True
        hits.append(inline(**fields))
    return f'  {{ tag = "{tag}", hits = [' + ", ".join(hits) + "] },"


# (niveau, motif x/., vélocité de base, durée, accents, options)
COMPING = {
    "cha_cha": [  # G2G : `x...x...x.x.x...` 11 %, `x.x...x.x.x...x.` 10 %, `x...x...x...x...` 8 %, `......x...x.x...` 5,6 % ; vélocité 65
        ("sparse", "x...x...x...x...", 62, 3, {0: 4}, {}),
        ("sparse", "x.......x.......", 60, 6, {}, {}),
        ("sparse", "......x...x.x...", 60, 2, {6: 4}, {}),
        ("medium", "x...x...x.x.x...", 66, 2, {0: 4, 8: 2}, {}),
        ("medium", "x.x...x.x.x...x.", 64, 2, {6: 6}, {}),
        ("medium", "x...x.x.x...x...", 66, 2, {0: 4}, {}),
        ("dense", "x.x...x.x.x.x.x.", 68, 2, {0: 4, 6: 6}, {}),
        ("dense", "x...x.x.x.x.x.x.", 68, 2, {0: 4, 6: 6}, {}),
        ("dense", "x.x...x.x.x.x...", 66, 2, {0: 4, 6: 4}, {"ghosts": (2,)}),
    ],
    "bolero": [  # G2G : arpégé, `x.x.x.x.x.x.x.x.` 15 %, vélocité 56 (la plus basse des sous-styles)
        ("sparse", "x...x...x...x...", 54, 4, {0: 4}, {"direction": "arpege"}),
        ("sparse", "x...............", 54, 12, {}, {"direction": "arpege"}),
        ("sparse", "x.....x.x.......", 54, 4, {0: 4}, {"direction": "arpege"}),
        ("medium", "x.x.x.x.x.x.x.x.", 56, 2, {0: 4, 8: 2}, {"direction": "arpege"}),
        ("medium", "x.x.x...x.x.x.x.", 56, 2, {0: 4}, {"direction": "arpege"}),
        ("medium", "..x...x...x...x.", 54, 4, {}, {"direction": "arpege"}),
        ("dense", "x.x.x.x.x.x.x.x.", 60, 2, {0: 4, 6: 3, 14: 4}, {"direction": "arpege"}),
        ("dense", "x.x.x.x...x.x.x.", 58, 2, {0: 4}, {"direction": "arpege"}),
        ("dense", "x.x.x.x.x.x.x.x.", 58, 2, {0: 4, 8: 2}, {"direction": "arpege", "ghosts": (6,)}),
    ],
    "mambo": [  # G2G : `x...x...x.x.x.x.` 7,8 %, `..x...x.x...x...` 5,3 %, `.xxx.x.x.xxx.x.x` 3,8 %, `xxxxxxxxxxxxxxxx` 3 %, `x.x.x.x...x...x.` 2,6 % ; vélocité 61, hors temps 0,68 ; archives : `x.x.x.x.x.x.x.x.` 6,3 %
        ("sparse", "..x...x.x...x...", 58, 2, {6: 4}, {}),
        ("sparse", "x...x...x.x.x.x.", 58, 2, {0: 4, 14: 4}, {}),
        ("sparse", "x.......x...x...", 56, 3, {}, {}),
        ("medium", "x...x...x.x.x.x.", 62, 2, {0: 4, 14: 4}, {}),
        ("medium", "x.x.x.x...x...x.", 62, 2, {0: 4, 14: 4}, {}),
        ("medium", ".xxx.x.x.xxx.x.x", 60, 1, {7: 6, 15: 6}, {"ghosts": (1, 3, 5, 9, 11, 13)}),
        ("dense", "x.x.x.x.x.x.x.x.", 66, 2, {6: 4, 14: 6}, {}),
        ("dense", ".xxx.x.x.xxx.x.x", 62, 1, {7: 6, 15: 6}, {"ghosts": (1, 3, 5, 9, 11, 13)}),
        ("dense", "xxxx.x.x.xxx.x.x", 62, 1, {0: 4, 7: 6, 15: 6}, {"ghosts": (1, 2, 3, 5, 9, 11, 13)}),
    ],
    "songo": [  # G2G : `..x.x.x...x...x.` 11,6 %, `..x...x...x...x.` 7,7 %, `.x.xxx.x.xxx..x.` 7,1 % ; vélocité 67, hors temps 0,7
        ("sparse", "..x...x...x...x.", 64, 2, {6: 4}, {}),
        ("sparse", "..x.....x.....x.", 62, 3, {}, {}),
        ("sparse", "..x...x.......x.", 62, 2, {6: 4}, {}),
        ("medium", "..x.x.x...x...x.", 67, 2, {6: 4, 14: 4}, {}),
        ("medium", "..x.x...x.x...x.", 66, 2, {2: 2, 14: 4}, {}),
        ("medium", "..x...x...x.x.x.", 66, 2, {6: 4}, {}),
        ("dense", "..x.x.x...x.x.x.", 68, 2, {6: 4, 14: 4}, {}),
        ("dense", ".x.xxx.x.xxx..x.", 62, 1, {4: 8, 10: 8, 14: 8}, {"ghosts": (1, 3, 7, 9, 11)}),
        ("dense", "x.x.x.x...x.x.x.", 68, 2, {6: 4, 14: 4}, {}),
    ],
}
COMPING_PHRASES = [  # (niveau, [indices relatifs dans les trois motifs du niveau], poids, place)
    ("a", [0, 1], 2, "any"), ("b", [1, 0], 2, "any"), ("c", [2, 0], 1, "any"), ("d", [0, 1, 2, 1], 2, "any"),
    ("e", [1, 2], 1, "part_end"), ("f", [2, 0], 1, "part_end"),
]
FIRST_MOTIF = 12  # 12 motifs de comping existants (indices 0 à 11)


# ── Percussion latine : figures par sous-style, par niveau (MESURÉES quand G2G ou GMD donnent une figure, sinon métier) ─
# (voix, motif x/., options). Chaque figure a une version B (mesure impaire de la phrase) : mêmes voix, une attaque déplacée.
LATIN = {
    "cha_cha": {  # G2G : güiro `x...x.x.x...x.x.` 79 %, cloche `x...x...x...x...` 26–38 %, conga `....x.......x.x.`, bongo `x.x...x.x.x.....`, maracas `..xx..xx..xx..xx`
        "sparse": [("guiro_short", "x...x.x.x...x.x.", {}), ("cowbell", "x...x...x...x...", {"delta_velocity": -8}),
                   ("conga_mute", "....x.......x...", {}), ("conga_open", "..............x.", {})],
        "medium": [("maracas", "..xx..xx..xx..xx", {"delta_velocity": -6}), ("bongo_hi", "x.x...x.x.x.....", {"delta_velocity": -6})],
        "dense": [("conga_low", "x.......x.......", {}), ("timbale_hi", "..........x...x.", {"probability": 0.5}),
                  ("bongo_lo", "......x.........", {})],
    },
    "bolero": {  # G2G : bongo martillo `x.x...x.x.......`, maracas `..x.x..xx...x..x`, cloche `....x.....x.....`, conga `....x.....x.x.x.`
        "sparse": [("bongo_lo", "x.......x.......", {"delta_velocity": -4}), ("bongo_hi", "..x...x.........", {"delta_velocity": -8}),
                   ("maracas", "..x.x..xx...x..x", {"delta_velocity": -6})],
        "medium": [("cowbell", "....x.....x.....", {"delta_velocity": -14}), ("conga_mute", "....x.....x.....", {"delta_velocity": -4}),
                   ("conga_open", "............x.x.", {"delta_velocity": -6})],
        "dense": [("guiro_short", "x...x.x.x...x.x.", {"delta_velocity": -4}), ("shaker", "x.x.x.x.x.x.x.x.", {"delta_velocity": -10})],
    },
    "mambo": {  # G2G : conga `x.x.x.x.x.x.x.x.` 36 %, güiro `x..xx..xx..xx..x` 84 %, cloche `..xx..xx..xx..xx` 21 % / `x...x...x.x...x.` 14 %, timbale pas 10 et 14, bongo `x.x.....x.x.....`
        "sparse": [("conga_mute", "x.x.x.x.x.x.x.x.", {"delta_velocity": -4}), ("cowbell", "x...x...x...x...", {"delta_velocity": -6})],
        # P3 : G2G joue toutes les familles en continu (maracas 8,4 coups par mesure, timbale pas 10 à 0,69 et 14 à 0,64) : maracas en croches et
        # timbale (probabilités mesurées) dès le niveau `medium`, seul entendu dans une exposition de 32 mesures ; au sommet, maracas en doubles croches.
        "medium": [("guiro_long", "x..xx..xx..xx..x", {"delta_velocity": -4}), ("cowbell", "..xx..xx..xx..xx", {"delta_velocity": -10}),
                   ("conga_low", "x.......x.......", {}), ("maracas", "x.x.x.x.x.x.x.x.", {"delta_velocity": -4}),
                   ("timbale_hi", "..........x...x.", {"probability": 0.65})],
        "dense": [("maracas", "xxxxxxxxxxxxxxxx", {"delta_velocity": -12}), ("timbale_hi", "......x...x...x.", {"probability": 0.3}),
                  ("bongo_lo", "x.x.....x.x.....", {"delta_velocity": -4}), ("timbale_low", "....x.......x...", {"probability": 0.5})],
    },
    "songo": {  # G2G (12 pièces) : conga pas 2 (.76), 4 (.54), 8 (.52), 10 (.63), 12 (.85), 14 (.93), cloche `x.......x.......` 38 %, güiro `x..xx..xx..xx..x` 88 %,
        # shaker `x.x.x.x.x.x.x.x.` 90 %, timbale `......x...x.x.x.` 20 %, bongo `x.x...x.........` 29 %, maracas `x.x.xx.x........` 42 %
        "sparse": [("cowbell", "x.......x.......", {}), ("conga_mute", "....x.......x...", {}),
                   ("conga_open", "..x.......x...x.", {}), ("conga_low", "........x.......", {})],
        "medium": [("guiro_long", "x..xx..xx..xx..x", {}), ("shaker", "x.x.x.x.x.x.x.x.", {})],
        "dense": [("timbale_hi", "......x...x.x.x.", {}), ("bongo_hi", "x.x...x.........", {}),
                  ("maracas", "x.x.xx.x........", {})],
    },
}
# `son` : côté « three » (clave aux pas 0, 6, 12) ou « two » (4, 8) ; mêmes figures des deux côtés, la clave seule change de côté.
# G2G (20 pièces) : conga `....x.......x.x.` 42 % (pas 4 et 12 : .96, 14 : .67 ; IEMP, jeu humain : 4 .84/.93, 12 .86/.86, 14 .78/.82, et 2
# .75/.61, 10 .84/.88), cloche `x.......x.......` 88 % (IEMP : temps 1 et 3 de chaque mesure .72 à .89), güiro `x...x.x.x...x.x.` 96 %, bongo martillo
# `x.x...x.x.x.....` 33 % ; la cloche de ride (touche 53) des figures de 019 devient la cloche (cowbell, 56), le seul timbre de cloche des sources.
SON = {
    "sparse": [("conga_mute", "....x.......x...", {}), ("conga_open", "..............x.", {}), ("cowbell", "x.......x.......", {})],
    "medium": [("conga_open", "..x.......x.....", {"probability": 0.75}), ("guiro_long", "x.......x.......", {}),
               ("guiro_short", "....x.x.....x.x.", {}), ("bongo_lo", "x.......x.......", {}), ("bongo_hi", "..x...x...x.....", {})],
    "dense": {  # cloche de 019 conservée au sommet (métier : les temps, plus le pas accentué par la clave), bongo, maracas, timbales
        "three": [("cowbell", "....x.x...x.x...", {}), ("bongo_hi", "..............x.", {"delta_velocity": -8}),
                  ("maracas", "....x.......x...", {"delta_velocity": -6}), ("timbale_hi", "..........x.....", {"probability": 0.35}),
                  ("timbale_low", "...............x", {"probability": 0.3})],
        "two": [("cowbell", "....x.....x.x.x.", {}), ("bongo_hi", "..............x.", {"delta_velocity": -8}),
                ("maracas", "....x.......x...", {"delta_velocity": -6}), ("timbale_hi", "..x.............", {"probability": 0.35}),
                ("timbale_low", "...............x", {"probability": 0.3})],
    },
}
SON_CLAVE = {"three": [0, 6, 12], "two": [4, 8]}
# Variante B : une attaque de la première figure déplacée d'une double croche (la phrase respire d'une mesure à l'autre).
B_SHIFT = {"cha_cha": ("guiro_short", 12, 14), "bolero": ("maracas", 12, 13), "mambo": ("cowbell", 14, 15)}
# `songo` : la cloche de la mesure B ajoute les pas 6 et 14 (G2G : `x.....x.x.....x.` 33 % des mesures, contre `x.......x.......` 38 %).
B_ADD = {"songo": ("cowbell", [6, 14])}

# Kit : rôle de la banque → voix du profil ; seuils de probabilité par pas selon la densité (réglages de service)
KIT_VOICE = {"kick": "kick", "hat_pedal": "hat_pedal", "hat_closed": "hat_closed", "hat_open": "hat_open", "ride": "ride",
             "ride_bell": "ride_bell", "snare": "snare", "sidestick": "sidestick", "tom": "tom_high", "crash": "crash"}
# Voix ajoutées aux 22 de 019 : charleston ouvert (GM 46) et cymbale crash (GM 49), mesurés dans G2G, LMD et les archives MIDI.
NEW_VOICES = [("hat_open", 46, 44), ("crash", 49, 52)]
KIT_THRESHOLD = {
    0: {"kick": 0.35, "hat_pedal": 0.5, "hat_closed": 0.45, "ride": 0.4, "sidestick": 0.3, "ride_bell": 0.3},
    1: {"hat_pedal": 0.25, "hat_closed": 0.25, "ride": 0.2, "sidestick": 0.15, "snare": 0.25, "ride_bell": 0.12,
        "tom": 0.1, "hat_open": 0.1, "crash": 0.15},
    2: {"hat_pedal": 0.15, "hat_closed": 0.15, "ride": 0.12, "sidestick": 0.1, "snare": 0.12, "ride_bell": 0.06,
        "tom": 0.06, "hat_open": 0.06, "crash": 0.1},
}
# 021/R2 : aux densités 1 et 2 la grosse caisse n'est plus tirée pas par pas (des pas indépendants à 0,2–0,5 donnent des mesures que la banque
# ne contient pas : couverture des motifs de grosse caisse 0,74 → 0,46 pour le mambo) mais jouée en MOTIFS DE MESURE de la banque (`kick_patterns`
# de chaque source du kit, motif vide compris), un pattern par motif, tirés au poids mesuré ; la densité 0 garde les seuils par pas.
KICK_MIN_SHARE = 0.05  # part minimale d'un motif (moyenne pondérée des sources, renormalisée sur les motifs de la grille) pour entrer
KICK_MAX_MOTIFS = 3
# Le moteur refuse plus de 256 phrases de percussion (`MAX_PHRASES`) : le `son` en garde 72 (019, P2), les quatre autres sous-styles se partagent le
# reste (46 chacun) : trois niveaux × deux formes de phrase × (trois motifs de grosse caisse aux densités 1 et 2 + une phrase à la densité 0) = 42.
KIT_PHRASES = [([0, 1], 6, "any"), ([0, 1], 3, "part_end")]
KIT_SOURCES = {  # sources directes de la couche batterie (poids) ; médiane par pas si trois, moyenne pondérée sinon
    "cha_cha": {"groove2groove": 1, "midi_archives": 1},
    "bolero": {"groove2groove": 1, "lmd": 1, "midi_archives": 1},
    "mambo": {"groove2groove": 1, "midi_archives": 1},
    "songo": {"gmd": 2, "groove2groove": 1},
}


def kit_vectors(refs: Path, sub: str) -> dict[str, list[float]]:
    data = json.loads((refs / f"afrocuban_{sub}.json").read_text(encoding="utf-8"))
    per_source = {}
    for sid, weight in KIT_SOURCES[sub].items():
        drums = data["sources"][sid]["drums"]
        per_source[sid] = (weight, drums["step_probability_by_role"][GRID])
    out: dict[str, list[float]] = {}
    for role in KIT_VOICE:
        vectors = [(w, [float(x or 0.0) for x in by_role.get(role, [0.0] * 16)]) for w, by_role in per_source.values()]
        if len(vectors) >= 3:
            out[role] = [statistics.median(v[step] for _, v in vectors) for step in range(16)]
        else:
            total = sum(w for w, _ in vectors)
            out[role] = [sum(w * v[step] for w, v in vectors) / total for step in range(16)]
    return out


def kick_motifs(refs: Path, sub: str) -> list[tuple[str, int]]:
    """Motifs de grosse caisse d'une mesure (`x` attaque, `.` silence, 16 pas) du kit d'un sous-style et leur poids (entier, centièmes) :
    `kick_patterns` de chaque source du kit (vus dans au moins deux pièces), part renormalisée sur les motifs de la grille droite, moyenne
    pondérée par `KIT_SOURCES` ; au plus `KICK_MAX_MOTIFS` motifs de part ≥ `KICK_MIN_SHARE`, renormalisés."""
    data = json.loads((refs / f"afrocuban_{sub}.json").read_text(encoding="utf-8"))
    acc: dict[str, float] = {}
    total = 0.0
    for sid, weight in KIT_SOURCES[sub].items():
        patterns = [p for p in data["sources"][sid]["drums"].get("kick_patterns", []) if p["grid"] == GRID]
        if not patterns:
            continue
        mass = sum(p["share"] for p in patterns)
        for p in patterns:
            acc[p["pattern"]] = acc.get(p["pattern"], 0.0) + weight * p["share"] / mass
        total += weight
    kept = sorted(((m, v / total) for m, v in acc.items() if v / total >= KICK_MIN_SHARE), key=lambda mv: (-mv[1], mv[0]))[:KICK_MAX_MOTIFS]
    mass = sum(v for _, v in kept)
    return [(m, max(1, round(100 * v / mass))) for m, v in kept]


def kit_hits(vectors: dict[str, list[float]], density: int) -> list[dict]:
    hits = []
    for role, threshold in KIT_THRESHOLD[density].items():
        for step, p in enumerate(vectors[role]):
            if p >= threshold:
                voice = KIT_VOICE[role] if role != "tom" else ("tom_high" if step < 12 else "tom_low")
                hit = dict(step=step, voice=voice)
                if p < 0.9:
                    hit["probability"] = round(p, 2)
                hits.append(hit)
    return hits


# Niveau de la couche latine (P2, `specs/021-sous-styles/p2-percussions-latines.md`) : vélocité moyenne mesurée par famille de voix
# dans Groove2Groove (`son` : 20 pièces ; `songo` : 12 pièces ; L1 § 6), appliquée par un décalage `delta_velocity` à la vélocité de base de
# chaque voix (celle de 019). Une famille absente de la table garde la vélocité de 019 (maracas et timbales du `son`, tom : aucune mesure directe ; G2G n'a ni maracas ni timbale pour le `son`).
VOICE_FAMILY = {"conga_low": "conga", "conga_open": "conga", "conga_mute": "conga", "bongo_hi": "bongo", "bongo_lo": "bongo",
                "timbale_hi": "timbale", "timbale_low": "timbale", "guiro_long": "guiro", "guiro_short": "guiro",
                "cowbell": "cloche", "claves": "claves", "maracas": "maracas", "shaker": "shaker"}
VELOCITY_G2G = {
    "son": {"conga": 96, "cloche": 99, "bongo": 78, "guiro": 90, "claves": 89},
    "songo": {"conga": 77, "cloche": 70, "guiro": 75, "timbale": 77, "bongo": 59, "maracas": 78, "shaker": 52},
}
# `mambo` n'a PAS de niveau mesuré (P3) : la couche latine de 019 y est à -10 dB du mix (G2G : -3,7 dB), mais la remonter à la vélocité de G2G
# fait tomber P(Latin---Mambo) du juge L4 de 0,22 % à 0,09 % (16 graines) ; le niveau reste celui de 019 jusqu'à l'écoute de William.
# Budget du mixage (P2, mesures dans `specs/021-sous-styles/p2-percussions-latines.md`) : à la vélocité de G2G, la couche latine du `son`
# fait monter le mix natif de 2,6 LU et sa crête vraie à +4 dBFS (base : -0,5), car le mixage de 019 est réglé sur les accords, la basse et
# un kit qui joue en continu. `LEVEL_SCALE` ramène la vélocité mesurée par famille : la conga garde l'échelle 1 (sa piste a de la marge,
# crête -3 dBFS, et c'est la voix dont dépend le juge L4 : la couper fait tomber P(cible) de 4,8 % à 0,7 %) ; la cloche, le bongo, le güiro
# et les claves, dont les attaques tombent ensemble sur les temps 1 et 3 et font la crête du mix natif, sont baissés (couper la cloche ou
# le bongo ne change pas P(cible)). `KIT_DELTA` baisse le kit sous la couche latine : le `son` de G2G n'a presque pas de kit (grosse
# caisse 0,56 par mesure, aucun dans IEMP) et le juge L4 monte quand le kit baisse (kit ×0,5 : P(cible) ×1,4 pour le `son`, ×1,7 pour le `songo`).
LEVEL_SCALE = {"son": {"conga": 1.0, "cloche": 0.6, "bongo": 0.7, "guiro": 0.85, "claves": 0.8}, "songo": {}}  # échelle par famille ; 1 par défaut
KIT_DELTA = {"son": -18, "songo": -8}
VELOCITY_TARGET = {sub: {fam: round(v * LEVEL_SCALE[sub].get(fam, 1.0)) for fam, v in fams.items()} for sub, fams in VELOCITY_G2G.items()}


def voice_velocities(path: Path) -> dict[str, int]:
    return {v["name"]: v["velocity"] for v in tomllib.loads(path.read_text(encoding="utf-8"))["voices"]}


def with_levels(sub: str, hits: list[dict], base: dict[str, int]) -> list[dict]:
    """Ajoute à chaque coup latin le décalage qui amène sa voix à la vélocité mesurée de sa famille (`VELOCITY_TARGET`)."""
    out = []
    for hit in hits:
        hit = dict(hit)
        target = VELOCITY_TARGET.get(sub, {}).get(VOICE_FAMILY.get(hit["voice"], ""))
        if target is not None:
            delta = target - base[hit["voice"]] + hit.pop("delta_velocity", 0)
            if delta:
                hit["delta_velocity"] = delta
        out.append(hit)
    return out


def latin_hits(sub: str, level: str, bar: str, base: dict[str, int]) -> list[dict]:
    hits = []
    for lv in LEVELS[: LEVELS.index(level) + 1]:
        for voice, pattern, opts in LATIN[sub][lv]:
            for step in steps(pattern):
                hits.append(dict(step=step, voice=voice, **opts))
    if bar == "B":
        if sub in B_ADD:
            voice, extra = B_ADD[sub]
            hits += [dict(step=step, voice=voice) for step in extra]
        else:
            voice, old, new = B_SHIFT[sub]
            for hit in hits:
                if hit["voice"] == voice and hit["step"] == old:
                    hit["step"] = new
                    break
    return with_levels(sub, hits, base)


def son_latin_hits(level: str, side: str, base: dict[str, int]) -> list[dict]:
    hits = [dict(step=step, voice="claves") for step in SON_CLAVE[side]]
    for lv in LEVELS[: LEVELS.index(level) + 1]:
        figures = SON[lv][side] if isinstance(SON[lv], dict) else SON[lv]
        for voice, pattern, opts in figures:
            hits += [dict(step=step, voice=voice, **opts) for step in steps(pattern)]
    return with_levels("son", hits, base)


KIT_VELOCITY_MIN = 4  # vélocité effective minimale d'un coup de kit (le moteur refuse une vélocité négative)


def with_kit_delta(sub: str, hits: list[dict], base: dict[str, int]) -> list[dict]:
    out = []
    for hit in hits:
        hit = dict(hit)
        delta = hit.pop("delta_velocity", 0) + KIT_DELTA.get(sub, 0)
        assert base[hit["voice"]] + delta >= KIT_VELOCITY_MIN, f"kit de {sub} : {hit['voice']} sous la vélocité minimale"
        if delta:
            hit["delta_velocity"] = delta
        out.append(hit)
    return out


# Patterns 0 à 35 (`son`, 019) : la batterie (kit GMD, déjà retouchée par Q0 : voix du kit, y compris la cloche de ride PROBABILISTE du
# kit) est conservée ligne pour ligne, plus `KIT_DELTA` ; la couche latine (claves, congas, cloche, bongos, güiro, shaker, maracas,
# timbales, et la cloche de ride de 019 sans probabilité) est réécrite depuis `SON`. Le décalage de kit déjà appliqué est écrit dans
# l'en-tête du pattern (`Batterie P2 : décalage n.`) : le relire retire l'ancien avant d'appliquer le nouveau (idempotent).
SON_KIT_VOICES = {"kick", "hat_pedal", "hat_closed", "ride", "snare", "sidestick", "tom_high", "tom_low"}
SON_HEADER = re.compile(r"^(# (\d+) : densité (\d), (sparse|medium|dense), kit « \w+ », mesure « (three|two) »\.)(?: Batterie P2 : décalage (-?\d+)\.)?"
                        r"(\n\[\[patterns\]\]\n(?:.*\n){3}hits = \[\n)((?:  \{.*\n)*)", re.M)
HIT_LINE = re.compile(r'^  \{ step = (\d+), voice = "(\w+)"')
DELTA = re.compile(r", delta_velocity = (-?\d+)")


def rewrite_son(text: str, base: dict[str, int]) -> str:
    def block(m: re.Match) -> str:
        level, side, applied = m.group(4), m.group(5), int(m.group(6) or 0)
        shift = KIT_DELTA.get("son", 0)
        kept = []
        for line in m.group(8).splitlines(keepends=True):
            step, voice = HIT_LINE.match(line).groups()
            if voice in SON_KIT_VOICES or (voice == "ride_bell" and "probability" in line):
                d = DELTA.search(line)
                original = (int(d.group(1)) if d else 0) - applied
                delta = original + shift
                assert base[voice] + delta >= KIT_VELOCITY_MIN, f"kit du son : {voice} sous la vélocité minimale"
                line = DELTA.sub("", line).replace(" },", (f", delta_velocity = {delta}" if delta else "") + " },")
                kept.append(((int(step), voice), line))
        latin = [((h["step"], h["voice"]), "  " + inline(**h) + ",\n") for h in son_latin_hits(level, side, base)]
        header = m.group(1) + (f" Batterie P2 : décalage {shift}." if shift else "") + m.group(7)
        return header + "".join(line for _, line in sorted(kept + latin, key=lambda kl: kl[0]))
    text, n = SON_HEADER.subn(block, text)
    assert n == 36, f"patterns du son : {n} blocs lus au lieu de 36"
    return text


def percussion_block(refs: Path, base: dict[str, int]) -> str:
    out = [f'[[voices]]\nname = "{name}"\nnote = {note}\nvelocity = {vel}\ntrack = "PercussionHigh"\n' for name, note, vel in NEW_VOICES]
    index = {}
    n = 36  # patterns existants : 0 à 35
    motifs = {}
    for sub in SUBS:
        vectors = kit_vectors(refs, sub)
        motifs[sub] = kick_motifs(refs, sub)
        for density in range(3):
            kit = with_kit_delta(sub, kit_hits(vectors, density), base)
            variants = [(None, 1)] if density == 0 else motifs[sub]
            for level in LEVELS:
                for bar in "AB":
                    for k, (motif, weight) in enumerate(variants):
                        kick = with_kit_delta(sub, [dict(step=step, voice="kick") for step in steps(motif)], base) if motif else []
                        hits = latin_hits(sub, level, bar, base) + kit + kick
                        hits.sort(key=lambda h: (h["step"], h["voice"]))
                        index[sub, density, level, bar, k] = n
                        label = f", grosse caisse {motif}" if motif else ""
                        out.append(f"# {n} : {sub}, densité {density}, {level}, mesure {bar}{label}.\n[[patterns]]\ndensity = {density}\n"
                                   f'tag = "{sub}_{level}"\nweight = {weight}\nhits = [\n'
                                   + "".join("  " + inline(**h) + ",\n" for h in hits) + "]\n")
                        n += 1
    for sub in SUBS:
        for density in range(3):
            variants = [(None, 1)] if density == 0 else motifs[sub]
            for level in LEVELS:
                for k, (_, mweight) in enumerate(variants):
                    for seq, weight, at in KIT_PHRASES:
                        ids = [index[sub, density, level, "AB"[i], k] for i in seq]
                        out.append(f'[[phrases]]\ndensity = {density}\ntag = "{sub}_{level}"\nweight = {weight * mweight}\nat = "{at}"\npatterns = {ids}\n')
    return "\n".join(out)


# ── Arcs par sous-style ──────────────────────────────────────────────────────────────────────────────────────────
# (échelle d'intensité, exposition, retombée, stop-time au sommet, cuivres au sommet)
ARCS = {
    "cha_cha": dict(k=1.0, stop=True, brass=False),
    "bolero": dict(k=0.85, stop=False, brass=False),
    "mambo": dict(k=1.1, stop=True, brass=False),
    "mambo_cuivres": dict(k=1.1, stop=True, brass=True),
    "songo": dict(k=1.05, stop=True, brass=False),
}


def arc_block(name: str, tag: str, k: float, stop: bool, brass: bool) -> str:
    def f(x):  # intensité / densité mises à l'échelle du sous-style
        return scalar(round(min(x * k, 1.6), 2))

    def tg(level, weight=None):
        return inline(tag=f"{tag}_{level}") if weight is None else inline(tag=f"{tag}_{level}", weight=weight)

    top_instr = ", instruments = { chords_program = 61 }" if brass else ""
    top_break = ('breaks = [{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }]' if stop else
                 'breaks = [{ start = -1, bars = 1, chance = 0.4, tracks = ["Chords"] }]')
    fall_break = ('breaks = [{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }]' if stop else
                  'breaks = [{ start = -1, bars = 1, tracks = ["Chords"] }]')
    return f"""
[arcs.{name}]
repeat_from = 1

[[arcs.{name}.stages]]
choruses = 1
variants = [
  {{ weight = 3, intensity = {f(0.65)}, density = {f(0.65)}, comping = [{tg("sparse")}], percussion = [{tg("sparse")}] }},
  {{ weight = 1, intensity = {f(0.75)}, density = {f(0.75)}, comping = [{tg("sparse", 1)}, {tg("medium", 1)}], percussion = [{tg("sparse")}] }},
]

[[arcs.{name}.stages]]
choruses = 2
variants = [
  {{ weight = 2, comping = [{tg("medium")}], percussion = [{tg("medium")}], breaks = [{{ start = 9, bars = 1, chance = 0.4, tracks = ["Chords"] }}] }},
  {{ weight = 1, intensity = {f(1.1)}, density = {f(1.1)}, comping = [{tg("medium", 1)}, {tg("dense", 1)}], percussion = [{tg("medium")}], breaks = [{{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }}] }},
]

[[arcs.{name}.stages]]
choruses = 1
variants = [
  {{ intensity = {f(1.3)}, density = {f(1.25)}{top_instr}, comping = [{tg("dense")}], percussion = [{tg("dense")}], {top_break} }},
]

[[arcs.{name}.fall]]
intensity = {f(0.6)}
density = {f(0.6)}
comping = [{tg("sparse")}]
percussion = [{tg("sparse")}]
{fall_break}
"""


ORCHESTRE = """# Arc « orchestre » : exposition aux balais (kit 40), sommet aux cuivres (comping 61) ; un chorus qui ne déclare pas de
# programme rend ceux de la session. Mêmes étiquettes que l'arc par défaut.
[arcs.orchestre]
repeat_from = 1

[[arcs.orchestre.stages]]
choruses = 1
variants = [
  { weight = 3, intensity = 0.65, density = 0.65, instruments = { percussion_program = 40 }, comping = [{ tag = "sparse" }], percussion = [{ tag = "sparse" }] },
  { weight = 1, intensity = 0.75, density = 0.75, instruments = { percussion_program = 40 }, comping = [{ tag = "sparse", weight = 1 }, { tag = "medium", weight = 1 }], percussion = [{ tag = "sparse" }] },
]

[[arcs.orchestre.stages]]
choruses = 2
variants = [
  { weight = 2, comping = [{ tag = "medium" }], percussion = [{ tag = "medium" }], breaks = [{ start = 9, bars = 1, chance = 0.4, tracks = ["Chords"] }] },
  { weight = 1, intensity = 1.1, density = 1.1, comping = [{ tag = "medium", weight = 1 }, { tag = "dense", weight = 1 }], percussion = [{ tag = "medium" }], breaks = [{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }] },
]

[[arcs.orchestre.stages]]
choruses = 1
variants = [
  { intensity = 1.3, density = 1.25, instruments = { chords_program = 61 }, comping = [{ tag = "dense" }], percussion = [{ tag = "dense" }], breaks = [{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }] },
]

[[arcs.orchestre.fall]]
instruments = { percussion_program = 40 }
intensity = 0.6
density = 0.6
comping = [{ tag = "sparse" }]
percussion = [{ tag = "sparse" }]
breaks = [{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }]
"""


# ── Harmonie : une banque de boucles de seize mesures par sous-style (021/H2) ────────────────────────────────────────
# Chaque boucle est étiquetée du nom du sous-style ; la variante de session `sous_style` règle `harmony = [{ tag }]` et chaque
# chorus tire sa boucle dans la banque (mécanisme moteur : README des profils « Boucles d'accords étiquetées »).
#
# Les banques sont celles proposées par la tâche H1 (harmonium_lab `references/styles/harmonie/propositions.json` et README § 5),
# poids en centièmes. MESURÉ (H1 ; Chordonomicon pour le son (« son cubano » 39 pièces, « salsa » 269 en proxy), le bolero
# (1 518 + 612 chansons), le mambo (31) et le cha-cha-chá (7) : événements d'accord SANS durée ; MIDI d'amateurs à accords
# inférés — LMD, archives — 4 à 10 pièces par sous-style, biaisés) : part de mineur (son 36–37 %, bolero 29 %, cha-cha 43 %,
# mambo 33–45 %), suites d'accords les plus vues (bolero V7→I, IIm→V7→I, I→I7→IV, V7→I→V7→I ; son V7→I, I→V7, V7→Im,
# Im→IVm→V7 ; cha-cha Im→IVm→V7, Im→I7→IVm ; mambo V7→I, Im→bVII, Im→IVm, bVII→bVI→V→Im), accords distincts sur seize
# événements (5 à 6), dominantes secondaires du bolero ≈ 9 %, vamp rare au bolero (3 %), 10–20 % ailleurs.
# [INFERENCE] / RÈGLE DE MÉTIER (aucune source ne donne la durée d'un accord ni la forme) : un accord par mesure, deux par mesure
# aux cadences ; la forme « cuerpo (chanson) », « montuno » (vamp à deux ou trois accords) ou « cuerpo de huit mesures puis montuno
# de huit mesures » et ses poids ; la banque majeure du cha-cha (aucune source) ; le songo n'a aucune source d'harmonie : il joue
# la banque du son.
# Notation : « degré[qualité][:mesures] » (I, bII, II, … VII ; qualité : suffixe d'accord ; mesures : 1 par défaut, 0,5 pour deux
# accords dans la mesure), séparés par des espaces.
HARMONIE = {
    "bolero": [  # (poids, identifiant H1, structure, boucle)
        (35, "bolero_maj_iiV", "cuerpo", "I VIm IIm7 V7 I I7 IV IVm I VIm IIm7 V7 I IIm7:0.5 V7:0.5 I V7"),
        (25, "bolero_maj_shuttle", "cuerpo", "I V7 I V7 I I7 IV IVm I V7 I VI7 IIm7 V7 I V7"),
        (15, "bolero_maj_II7", "cuerpo", "I I II7 V7 I VIm II7 V7 I I7 IV IVm I V7 I V7"),
        (25, "bolero_min", "cuerpo", "Im Im V7 Im IVm IVm Im V7 Im IVm Im V7 Im bVI IIm7b5 V7"),
    ],
    "son": [  # (poids, identifiant H1, structure, boucle)
        (32, "son_maj_cuerpo", "cuerpo", "I V7 I V7 I I7 IV V7 I VIm IIm7 V7 I IV V7 I"),
        (20, "son_maj_cuerpo_montuno", "cuerpo+montuno", "I V7 I V7 I I7 IV V7 I IV V7 IV I IV V7 IV"),
        (8, "son_maj_montuno", "montuno", "I IV V7 IV I IV V7 IV I IV V7 IV I IV V7 IV"),
        (20, "son_min_cuerpo", "cuerpo", "Im V7 Im V7 Im IVm V7 Im Im bVI IIm7b5 V7 Im IVm V7 Im"),
        (14, "son_min_cuerpo_montuno", "cuerpo+montuno", "Im IVm V7 Im Im bVI V7 V7 Im IVm V7 Im Im IVm V7 Im"),
        (6, "son_min_montuno", "montuno", "Im V7 Im V7 Im V7 Im V7 Im V7 Im V7 Im V7 Im V7"),
    ],
    "cha_cha": [  # (poids, identifiant H1, structure, boucle)
        (22, "cha_min_cuerpo", "cuerpo", "Im Im IVm V7 Im Im I7 IVm Im V7 Im Im IVm V7 Im V7"),
        (8, "cha_min_montuno_dorien", "montuno", "Im IV7 Im IV7 Im IV7 Im IV7 Im IV7 Im IV7 Im IV7 Im IV7"),
        (10, "cha_min_cuerpo_montuno", "cuerpo+montuno", "Im IVm V7 Im Im I7 IVm V7 Im IV7 Im IV7 Im IV7 Im IV7"),
        (35, "cha_maj_cuerpo", "cuerpo", "I I IV V7 I VIm IIm7 V7 I I7 IV IVm I V7 I V7"),
        (25, "cha_maj_cuerpo_montuno", "cuerpo+montuno", "I VIm IIm7 V7 I I7 IV V7 I IV V7 IV I IV V7 IV"),
    ],
    "mambo": [  # (poids, identifiant H1, structure, boucle)
        (20, "mambo_min_cuerpo", "cuerpo", "Im:2 bVII bVI V7:2 Im:2 IVm V7 Im bVII bVI V7 Im V7"),
        (15, "mambo_min_montuno", "montuno", "Im bVII Im bVII Im bVII Im bVII Im bVII Im bVII Im bVII Im bVII"),
        (10, "mambo_min_cuerpo_montuno", "cuerpo+montuno", "Im IVm V7 Im Im bVII bVI V7 Im bVII Im bVII Im bVII Im bVII"),
        (25, "mambo_maj_cuerpo", "cuerpo", "I V7 I V7 I IV I V7 I I7 IV IVm I IIm7 V7 I"),
        (10, "mambo_maj_montuno", "montuno", "I IV I IV I IV I IV I IV I IV I IV I IV"),
        (20, "mambo_maj_cuerpo_montuno", "cuerpo+montuno", "I V7 I V7 I I7 IV V7 I IV V7 IV I IV V7 IV"),
    ],
}
HARMONIE["songo"] = HARMONIE["son"]
DEGREES = {"I": 0, "bII": 1, "II": 2, "bIII": 3, "III": 4, "IV": 5, "bV": 6, "V": 7, "bVI": 8, "VI": 9, "bVII": 10, "VII": 11}
CHORD = re.compile(r"^(b?(?:VII|VI|IV|V|III|II|I))(.*?)(?::(\d+(?:\.\d+)?))?$")


def parse_loop(text: str) -> list[tuple[int, str, int]]:
    """« I:2 V7 IIm7:0.5 » → [(0, "", 32), (7, "7", 16), (2, "m7", 8)] : (fondamentale, qualité, pas) ; accords identiques adjacents
    fusionnés ; seize mesures de seize pas."""
    chords: list[tuple[int, str, int]] = []
    for token in text.split():
        m = CHORD.match(token)
        assert m, f"accord illisible : {token}"
        root, quality, steps = DEGREES[m.group(1)], m.group(2), round(float(m.group(3) or 1) * 16)
        if chords and chords[-1][:2] == (root, quality):
            chords[-1] = (root, quality, chords[-1][2] + steps)
        else:
            chords.append((root, quality, steps))
    assert sum(c[2] for c in chords) == 16 * 16, f"{text} : {sum(c[2] for c in chords) / 16} mesures"
    return chords


def harmonie_block() -> str:
    out = ['[harmony.parts.Grille]', 'kind = "chord_loop"', 'loops = [']
    for sub, rows in HARMONIE.items():
        for weight, ident, part, text in rows:
            chords = ", ".join(inline(semitones=r, quality=q, steps=steps) for r, q, steps in parse_loop(text))
            out.append(f"  # {sub} : {ident} ({part})")
            out.append(f'  {{ weight = {weight}, tag = "{sub}", chords = [{chords}] }},')
    out.append("]")
    return "\n".join(out)


# ── Session ──────────────────────────────────────────────────────────────────────────────────────────────────────
# Tempo : plages de L1 § 6 (BPM en noires, convention du moteur) ; poids = répartition entre deux modes quand L1 en voit deux.
TEMPO = [  # (nom, sous-styles, poids, [bas, haut])
    ("son_pose", ["son"], 3, [105.0, 128.0]),
    ("son_anime", ["son"], 2, [129.0, 170.0]),
    ("cha_cha", ["cha_cha"], 1, [112.0, 135.0]),
    ("bolero", ["bolero"], 1, [80.0, 110.0]),
    ("mambo_lent", ["mambo"], 3, [120.0, 145.0]),
    ("mambo_vif", ["mambo"], 2, [175.0, 200.0]),
    ("songo", ["songo"], 1, [105.0, 130.0]),
]
SOUS_STYLES = [  # (nom, poids) : `son` majoritaire pour que le défaut reste proche de l'existant
    ("son", 6), ("cha_cha", 1), ("bolero", 1), ("mambo", 1), ("songo", 1),
]
KIT = [  # (nom, sous-styles, programme du kit)
    ("standard", None, 0), ("room", None, 8),
    ("power", ["son", "mambo", "songo"], 16),
    ("jazz", ["son", "cha_cha", "bolero", "songo"], 32),
    ("balais", ["bolero"], 40),
]
ENERGIE = [  # (nom, sous-styles, intensité, densité)
    ("tres_doux", ["bolero"], 0.7, 0.75),
    ("doux", ["son", "cha_cha", "bolero", "songo"], 0.85, 0.85),
    ("soutenu", ["son", "cha_cha", "mambo", "songo"], 1.15, 1.1),
    ("fort", ["mambo"], 1.3, 1.2),
]
ARC_VARIANTS = [  # (nom, sous-style, poids, arc nommé ou None = [arc] par défaut)
    ("classique", "son", 1, None), ("orchestre", "son", 1, "orchestre"),
    ("cha_cha", "cha_cha", 1, "cha_cha"), ("bolero", "bolero", 1, "bolero"),
    ("mambo", "mambo", 2, "mambo"), ("mambo_cuivres", "mambo", 1, "mambo_cuivres"),
    ("songo", "songo", 1, "songo"),
]
# Date de dernière modification de chaque variante des groupes exposés (`updated`, affichée par le studio) : le dernier PR qui a
# changé ce que la variante joue. `son` : banque de boucles d'accords de H2 (10 déc.) ; cha_cha, bolero, mambo, songo : kit remesuré de R2
# (11 déc.) ; claves : P1 (6 déc.), jamais retouchées. À mettre à jour quand une variante change (profiles/README.md, « Date d'une variante »).
UPDATED = {
    "son": "2026-12-10", "cha_cha": "2026-12-11", "bolero": "2026-12-11", "mambo": "2026-12-11", "songo": "2026-12-11",
    "trois_deux": "2026-12-06", "deux_trois": "2026-12-06", "au_hasard": "2026-12-06",
}
CLAVE = [("trois_deux", 1, "three_two"), ("deux_trois", 1, "two_three"), ("au_hasard", 2, "either")]


def when(subs) -> str:
    return "" if subs is None else f"when = {{ sous_style = {scalar(list(subs))} }}\n"


def session_toml() -> str:
    out = ["""# Habillage par graine (A2) et sous-styles (phase 021, P1). Un tirage par groupe, les groupes se combinent ; deux groupes
# ne règlent jamais le même champ. Programmes GeneralUser GS vérifiés (banque 0 : 0 piano, 4 piano électrique Tine, 24 guitare
# nylon, 32 contrebasse, 33 basse aux doigts, 35 fretless, 61 cuivres ; kits de la banque 128 : 0 standard, 8 room, 16 power,
# 32 jazz, 40 balais).
#
# Groupes exposés à l'hôte : `sous_style` (son, cha_cha, bolero, mambo, songo) et `clave` (trois_deux, deux_trois, au_hasard).
# Le sous-style règle les étiquettes de comping, de batterie, de basse et d'harmonie (boucles d'accords) ; `tempo`, `kit`, `energie` et `arc` en dépendent
# (`when`) : chacun garde, pour tout sous-style, au moins une variante tirable. Une variante imposée par l'hôte l'emporte même
# hors de sa condition. Plages de tempo : harmonium_lab references/styles/afrocuban-sous-styles.md § 6 (BPM en noires ; le
# comptage à la blanche donne la moitié). `son` majoritaire (poids 6 sur 10) : sans imposition le profil reste proche de
# l'existant.

exposed = ["sous_style", "clave"]
"""]
    tags = {s: ([("sparse", None), ("medium", None), ("dense", None)] if s == "son" else [(f"{s}_{lv}", None) for lv in LEVELS])
            for s, _ in SOUS_STYLES}
    for name, weight in SOUS_STYLES:
        tg = ", ".join(inline(tag=t) for t, _ in tags[name])
        out.append(f"""[[variants]]
group = "sous_style"
name = "{name}"
updated = "{UPDATED[name]}"
weight = {weight}
comping = [{tg}]
percussion = [{tg}]
bass = [{inline(tag=name)}]
harmony = [{inline(tag=name)}]
""")
    for name, weight, value in CLAVE:
        out.append(f'[[variants]]\ngroup = "clave"\nname = "{name}"\nupdated = "{UPDATED[name]}"\nweight = {weight}\nclave = "{value}"\n')
    out.append("# Tempo : bornes de `meter.min_bpm..max_bpm` (80 à 200), une plage par sous-style (deux modes pour `son` et `mambo`).\n")
    for name, subs, weight, (lo, hi) in TEMPO:
        out.append(f'[[variants]]\ngroup = "tempo"\nname = "{name}"\nweight = {weight}\n{when(subs)}bpm = [{lo:.1f}, {hi:.1f}]\n')
    out.append(TONALITE_COMPING_BASSE)
    out.append("# Kit : les balais (programme 40) ne se tirent que pour le bolero ; les kits qui ne conviennent pas à un sous-style\n"
               "# lui sont retirés (pas de power au bolero ni au cha-cha).\n")
    for name, subs, program in KIT:
        out.append(f'[[variants]]\ngroup = "kit"\nname = "{name}"\nweight = 1\n{when(subs)}'
                   f"instruments = {{ percussion_bank = 128, percussion_program = {program} }}\n")
    out.append(VOICING_REGISTRE)
    out.append("# Énergie : intensité basse au bolero, haute au mambo (règle de métier, aucune source ne mesure l'énergie).\n")
    for name, subs, intensity, density in ENERGIE:
        out.append(f'[[variants]]\ngroup = "energie"\nname = "{name}"\nweight = 1\n{when(subs)}intensity = {intensity}\ndensity = {density}\n')
    out.append("# Arc : l'arc par défaut (`arc.toml`) et « orchestre » pour le son ; un arc nommé par autre sous-style (étiquettes\n"
               "# propres, voir plus bas) ; « mambo_cuivres » joue les cuivres (programme 61) au sommet.\n")
    for name, sub, weight, arc in ARC_VARIANTS:
        arc_line = "" if arc is None else f'arc = "{arc}"\n'
        out.append(f'[[variants]]\ngroup = "arc"\nname = "{name}"\nweight = {weight}\n{when([sub])}{arc_line}')
    out.append("\n" + ORCHESTRE)
    for name, params in ARCS.items():
        tag = name if name != "mambo_cuivres" else "mambo"
        out.append(arc_block(name, tag, **params))
    return "\n".join(out)


TONALITE_COMPING_BASSE = """[[variants]]
group = "tonalite"
name = "do"
weight = 1
tonality = { key = 0, mode = "ionian" }

[[variants]]
group = "tonalite"
name = "re"
weight = 1
tonality = { key = 2, mode = "ionian" }

[[variants]]
group = "tonalite"
name = "fa"
weight = 1
tonality = { key = 5, mode = "ionian" }

[[variants]]
group = "tonalite"
name = "sol"
weight = 1
tonality = { key = 7, mode = "ionian" }

[[variants]]
group = "tonalite"
name = "la"
weight = 1
tonality = { key = 9, mode = "ionian" }

[[variants]]
group = "tonalite"
name = "si_bemol"
weight = 1
tonality = { key = 10, mode = "ionian" }

[[variants]]
group = "comping"
name = "piano"
weight = 1
instruments = { chords_program = 0 }

[[variants]]
group = "comping"
name = "piano_electrique"
weight = 1
instruments = { chords_program = 4 }

[[variants]]
group = "comping"
name = "guitare_nylon"
weight = 1
instruments = { chords_program = 24 }

[[variants]]
group = "basse"
name = "contrebasse"
weight = 1
instruments = { bass_program = 32 }

[[variants]]
group = "basse"
name = "basse_aux_doigts"
weight = 1
instruments = { bass_program = 33 }

[[variants]]
group = "basse"
name = "basse_fretless"
weight = 1
instruments = { bass_program = 35 }
"""

VOICING_REGISTRE = """[[variants]]
group = "voicing"
name = "serre"
weight = 1
voicing = "close_triad"

[[variants]]
group = "voicing"
name = "drop_2"
weight = 1
voicing = "drop2"

[[variants]]
group = "voicing"
name = "sans_fondamentale"
weight = 1
voicing = "rootless"

[[variants]]
group = "voicing"
name = "ouvert"
weight = 1
voicing = "open"

[[variants]]
group = "registre"
name = "normal"
weight = 2

[[variants]]
group = "registre"
name = "grave"
weight = 1
register_octaves = { Chords = -1 }
"""


# ── Insertion dans les fichiers du profil ───────────────────────────────────────────────────────────────────────

def splice(path: Path, name: str, text: str, before: str | None = None, at_end: bool = False, closing: str | None = None) -> None:
    """Remplace (ou insère) le bloc `# p1:début <name>` … `# p1:fin <name>` de `path`.

    `before` : motif regex de la ligne devant laquelle insérer ; `at_end` : fin de fichier ;
    `closing` : motif de la ligne `]` qui ferme un tableau en ligne (insère devant)."""
    start, end = f"# p1:début {name}", f"# p1:fin {name}"
    content = path.read_text(encoding="utf-8")
    block = f"{start}\n{text.rstrip()}\n{end}\n"
    pattern = re.compile(rf"^{re.escape(start)}\n.*?^{re.escape(end)}\n", re.S | re.M)
    if pattern.search(content):
        content = pattern.sub(lambda _: block, content, count=1)
    elif at_end:
        content = content.rstrip("\n") + "\n\n" + block
    elif closing is not None:
        m = re.search(closing, content, re.M)
        assert m, f"ancre introuvable : {closing}"
        content = content[: m.end(1)] + block + content[m.end(1):]
    else:
        assert before is not None
        m = re.search(before, content, re.M)
        assert m, f"ancre introuvable : {before}"
        content = content[: m.start()] + block + "\n" + content[m.start():]
    path.write_text(content, encoding="utf-8")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--refs", type=Path, required=True, help="harmonium_lab/references/styles (lecture seule)")
    args = ap.parse_args()

    (PROFIL / "session.toml").write_text(session_toml(), encoding="utf-8")

    profile = PROFIL / "profile.toml"
    # 1. étiquette `son` sur les gabarits de basse de 019 (hors du bloc p1)
    text = profile.read_text(encoding="utf-8")
    text = re.sub(r'(\[\[accompaniment\.bass\.templates\]\]\nweight = \d+\n)(?!tag = )', r'\1tag = "son"\n', text)
    profile.write_text(text, encoding="utf-8")
    # 2. gabarits de basse des sous-styles (avant les notes de passage)
    templates = BASS_HEADER + "\n".join(bass_template(sub, *row) for sub, rows in BASS.items() for row in rows)
    splice(profile, "basse", templates, before=r"^# Approche d'un changement d'accord")
    # 3. motifs de comping : dans le tableau `comping = [ … ]`
    motifs, index = [], FIRST_MOTIF
    phrases = []
    for sub, rows in COMPING.items():
        first = index
        for level, pattern, vel, dur, accents, opts in rows:
            motifs.append(motif(f"{sub}_{level}", pattern, vel, dur, accents, **opts))
            index += 1
        for k, level in enumerate(LEVELS):
            base = first + 3 * k
            for _, rel, weight, at in COMPING_PHRASES:
                ids = [base + i for i in rel]
                phrases.append(f'[[accompaniment.chords.phrases]]\ntag = "{sub}_{level}"\nweight = {weight}\nat = "{at}"\nmotifs = {ids}\n')
    splice(profile, "motifs", COMPING_HEADER + "\n".join(motifs), closing=r"(^comping = \[\n(?:(?!^\]$).*\n)*)")
    splice(profile, "phrases", "\n".join(phrases), before=r"^\[instruments\]")
    splice(profile, "spread", SPREAD, before=r"^\[instruments\]")

    # 3b. harmonie : banque de boucles par sous-style (remplace les cinq boucles de 019, sans étiquette)
    text = profile.read_text(encoding="utf-8")
    old = re.compile(r"^\[harmony\.parts\.Grille\]\n.*?^\]\n", re.S | re.M)
    if "# p1:début harmonie" in text:
        splice(profile, "harmonie", harmonie_block(), before=r"^\[accompaniment\]")
    elif old.search(text):
        profile.write_text(old.sub(lambda _: "# p1:début harmonie\n" + harmonie_block() + "\n# p1:fin harmonie\n", text, count=1), encoding="utf-8")
    else:
        splice(profile, "harmonie", harmonie_block(), before=r"^\[accompaniment\]")

    # 4. percussion
    perc = PROFIL / "percussion.toml"
    base = voice_velocities(perc)
    splice(perc, "patterns", PERCUSSION_HEADER + percussion_block(args.refs, base), at_end=True)
    text = rewrite_son(perc.read_text(encoding="utf-8"), base)
    extra = [f"{s}_{lv}" for s in SUBS for lv in ("medium", "dense")]
    text = re.sub(r'(\[\[fills\]\]\ndensity = \d\ntag = "(medium|dense)"\n)(?:tags = .*\n)?',
                  lambda m: m.group(1) + "tags = " + scalar([t for t in extra if t.endswith(m.group(2))]) + "\n", text)
    perc.write_text(text, encoding="utf-8")


SPREAD = """# Arpège du bolero : les accords « descendent » sur les temps et « montent » sur les croches, quelques dizaines de
# millisecondes entre les notes (G2G, comping du bolero : écart type de la mise en place 21,7 ms contre 3,7 ms joué plaqué ;
# l'écart choisi est une règle de métier, aucune mesure d'arpège). Seuls les coups de comping qui déclarent une
# direction sont étalés (les motifs du bolero) ; les autres restent plaqués, comme avant.
[accompaniment.chords.spread]
down_gap_ms = 16.0
up_gap_ms = 12.0
up_note_count = 3
gap_jitter = 0.3
anchor = 0.0
tempo_exponent = 0.0
ref_bpm = 127.0
max_spread_ratio = 0.4
velocity_slope = 4
velocity_jitter = 4"""

if __name__ == "__main__":
    main()
