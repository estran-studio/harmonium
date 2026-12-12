#!/usr/bin/env python3
"""021/G2 : sous-styles du profil `gmd_latin_brazilian_bossa` (`bossa`, `slow_bossa`).

Écrit, de façon idempotente, ce que les sous-styles ajoutent au profil distribué (même méthode que `p1/construire.py`) :

- `session.toml`    : réécrit en entier (groupe exposé `sous_style`, groupes couplés par `when`, arcs) ;
- `profile.toml`    : bornes de tempo, étiquettes et gabarits de basse, motifs et phrases de comping, banques de boucles d'accords,
                      entre des marqueurs `# g2:début <nom>` / `# g2:fin <nom>` ;
- `percussion.toml` : patterns, phrases et relances de batterie du sous-style lent, étiquettes supplémentaires des relances.

Les valeurs viennent des mesures du labo (`harmonium_lab/references/styles/bossa_{medium,slow}.json`, lecture seule, tâche
G2 ; règle de classement : `harmonium_lab/src/harmonium_lab/styles/bossa_build.py`) : motifs x/. de basse et de comping,
probabilités par pas du kit, vélocités moyennes, tempos. Ce que les sources ne mesurent pas (voicings, balais, grilles : durée
des accords, formes) est écrit en règle de métier et dit comme tel dans les commentaires et le README du profil (principe VII).

    python3 specs/021-sous-styles/g2/construire.py --refs <labo>/references/styles
"""

from __future__ import annotations

import argparse
import json
import re
import statistics
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "specs" / "021-sous-styles" / "p1"))
from construire import inline, scalar, steps  # noqa: E402  (helpers de format TOML de P1)

PROFIL = ROOT / "profiles" / "gmd_latin_brazilian_bossa"
SUBS = ("bossa", "slow_bossa")
LEVELS = ("sparse", "medium", "dense")


# ── Harmonie : banques de boucles de seize mesures par sous-style ───────────────────────────────────────────────
# Écriture : degré (`I`, `bVII`…) + suffixe de qualité (`maj7`, `m7`, `7`, `m7b5`, `7b9`, `dim7`, `m6`…), `:n` = n mesures (`:0.5` = une blanche).
# Les formes sont des règles de MÉTIER (aucune source ne donne la forme d'un chorus ni la durée d'un accord : Chordonomicon n'a pas de durée,
# les MIDI d'amateurs ont des accords inférés) ; ce sont des cycles génériques de jazz-bossa (tournes I–VIm–IIm–V, cadences II–V, dominantes
# secondaires, accords diminués de passage, substitution de triton, iv mineur), écrits ici, relatifs à la tonique, aucune œuvre reproduite ni
# nommée (D4). Cibles (harmonie de `bossa.json`, `harmonie/bossa.json`, WJazzD LATIN, LMD, RWC) : 1,2 changement d'accord par mesure,
# 7 accords distincts sur 16 mesures, ≈ 0 fenêtre de huit mesures en vamp, septièmes 59–73 %, dominantes 17–44 %, dominantes secondaires 3–13 %,
# 11 % de racines hors gamme, 30 % de pièces en mode mineur (poids mineurs 37 % (`bossa`) : un chorus tire sa boucle seul et la pièce de 48 mesures est lue
# mineure si la plupart de ses chorus le sont ; avec 30 % de poids la mesure en donne 12 %, `afrocuban` : même écart, H2).
HARMONIE = {
    "bossa": [  # (poids, identifiant, boucle)
        (14, "maj_tourne_cadences", "Imaj7 VIm7 IIm7 V7  Imaj7 VIm7 IIm7:0.5 V7:0.5 Imaj7  IIIm7 VI7 IIm7 V7  IIm7:0.5 V7:0.5 Imaj7 IIm7:0.5 V7:0.5 Imaj7"),
        (12, "maj_dominantes_secondaires", "Imaj7 IIIm7:0.5 VI7:0.5 IIm7 V7  Imaj7 I7 IVmaj7 IVm6:0.5 V7:0.5  Imaj7 VI7 IIm7 V7  IIIm7 bIIIdim7 IIm7 V7"),
        (10, "maj_cycle_des_quintes", "IIIm7 VI7 IIm7 V7  Imaj7 IVmaj7 VIIm7b5 III7b9  VIm7 II7 IIm7 V7  Imaj7 VIm7 IIm7:0.5 V7:0.5 Imaj7"),
        (10, "maj_diminues_et_triton", "Imaj7 bIIdim7 IIm7 V7  IIIm7 bIIIdim7 IIm7 bII7  Imaj7 VIm7 IIm7:0.5 V7:0.5 Imaj7  IVmaj7 IVm7:0.5 bVII7:0.5 IIIm7:0.5 VI7:0.5 IIm7:0.5 V7:0.5"),
        (8, "maj_i7_iv_mineur", "Imaj7 I7 IVmaj7 IVm6  IIIm7 VI7 IIm7 V7  Imaj7 VIm7 IIm7 bII7  Imaj7 IIIm7:0.5 VI7:0.5 IIm7:0.5 V7:0.5 Imaj7"),
        (18, "min_tourne", "Im7 Im6 IIm7b5:0.5 V7b9:0.5 Im7  IVm7 bVII7 bIIImaj7 bVImaj7  IIm7b5 V7b9 Im7 Im6  IVm7 bII7 IIm7b5:0.5 V7b9:0.5 Im7"),
        (14, "min_cadences", "Im7 IVm7 IIm7b5 V7b9  Im7 bVImaj7 IIm7b5:0.5 V7b9:0.5 Im7  IVm7 bVII7 bIIImaj7 bVImaj7  IIm7b5 V7b9 Im6 Im7"),
    ],
    "slow_bossa": [
        (12, "maj_lente_tourne", "Imaj7:2 VIm7:2 IIm7 V7 Imaj7 IVmaj7  IIIm7 VI7 IIm7 V7 Imaj7 VIm7 IIm7 V7"),
        (10, "maj_lente_iv_mineur", "Imaj7:2 IVmaj7:2 IIIm7 VI7 IIm7 V7  Imaj7 I7 IVmaj7 IVm6 IIIm7 bIIIdim7 IIm7 V7"),
        (8, "maj_lente_cadences", "Imaj7 IIIm7 IVmaj7 IVm6  Imaj7 VIm7 IIm7 V7  IIIm7 VI7 IIm7 V7  Imaj7 VI7 IIm7 V7"),
        (12, "min_lente", "Im6 Im7 IVm7:2 IIm7b5 V7b9 Im6:2 bVImaj7 bVII7 bIIImaj7 bVImaj7 IIm7b5 V7b9 Im6 V7b9"),
    ],
}
DEGREES = {"I": 0, "bII": 1, "II": 2, "bIII": 3, "III": 4, "IV": 5, "bV": 6, "V": 7, "bVI": 8, "VI": 9, "bVII": 10, "VII": 11}
CHORD = re.compile(r"^(b?(?:VII|VI|IV|V|III|II|I))(.*?)(?::(\d+(?:\.\d+)?))?$")


def parse_loop(text: str) -> list[tuple[int, str, int]]:
    """« Imaj7:2 V7 IIm7:0.5 » → [(0, "maj7", 32), (7, "7", 16), (2, "m7", 8)] : (fondamentale, qualité, pas) ; accords identiques adjacents
    fusionnés ; seize mesures de seize pas."""
    chords: list[tuple[int, str, int]] = []
    for token in text.split():
        m = CHORD.match(token)
        assert m, f"accord illisible : {token}"
        root, quality, n = DEGREES[m.group(1)], m.group(2), round(float(m.group(3) or 1) * 16)
        if chords and chords[-1][:2] == (root, quality):
            chords[-1] = (root, quality, chords[-1][2] + n)
        else:
            chords.append((root, quality, n))
    assert sum(c[2] for c in chords) == 16 * 16, f"{text} : {sum(c[2] for c in chords) / 16} mesures"
    return chords


def harmonie_block() -> str:
    out = ['[harmony.parts.Grille]', 'kind = "chord_loop"', "loops = ["]
    for sub, rows in HARMONIE.items():
        for weight, ident, text in rows:
            chords = ", ".join(inline(semitones=r, quality=q, steps=n) for r, q, n in parse_loop(text))
            out.append(f"  # {sub} : {ident}")
            out.append(f'  {{ weight = {weight}, tag = "{sub}", chords = [{chords}] }},')
    out.append("]")
    return "\n".join(out)


# ── Basse : gabarits par étiquette (MESURÉS : motifs x/. les plus vus, vélocité moyenne de G2G) ──────────────────
# (poids, motif x/., cycle, anticipation du pas 14 jouée comme relance de l'accord suivant ?, vélocité de base)
# `bossa` : les neuf gabarits de 019 (fondamentale, quinte au « et » du deux, fondamentale au trois ; Q1 : une mesure sur quatre se termine par
# l'anticipation) sont seulement étiquetés `bossa` ; les motifs de G2G absents des gabarits de 019 s'y ajoutent (`x.......x.......` et
# `x.....x.x.....x.` y sont déjà). `slow_bossa` : motifs de G2G (36 pièces : `x.....x.x.....x.` 34 %, `x.....x.....x...` 8,7 %,
# `......x...x.x.x.` 8,3 %, `x.....x.x...x.x.` 7,3 %, `......x.x...x.x.` 5,9 % ; la basse y saute le un dans 28 % des mesures, vélocité 73).
BASS = {
    "bossa": [  # G2G (112 pièces, vélocité 78) : `x.....x.x.......` 5,8 %, `x.......x.......` 10 % (tout gabarit attaque le pas 8 : un changement d'accord à la blanche reçoit sa basse)
        (2, "x.....x.x.......", ["root", "fifth", "root+1"], False, 80),
        (3, "x.......x.......", ["root", "fifth_if_held"], False, 78),
    ],
    "slow_bossa": [
        (5, "x.....x.x.....x.", ["root", "fifth", "root+1"], True, 74),
        (4, "x.....x.x.....x.", ["root", "fifth", "root+1", "fifth"], False, 74),
        (3, "x.....x.....x...", ["root", "fifth", "root"], False, 74),
        (3, "......x...x.x.x.", ["root", "fifth", "root"], True, 74),
        (3, "x.....x.x...x.x.", ["root", "fifth", "root+1", "fifth", "root"], False, 74),
        (2, "......x.x...x.x.", ["fifth", "root+1", "fifth"], True, 74),
        (1, "x.......x.......", ["root", "fifth_if_held"], False, 74),
    ],
}
BASS_HEADER = """# Sous-styles (021, G2) : gabarits de basse par étiquette (`bossa` : les neuf de 019 ci-dessus plus deux motifs de G2G ; `slow_bossa` : motifs x/. les plus
# vus dans Groove2Groove, poids = part de mesures, vélocité = moyenne mesurée). Écrits par `specs/021-sous-styles/g2/construire.py`. Un gabarit à
# `pickup` joue l'anticipation du pas 14 (basse de l'accord suivant)."""


def bass_template(sub: str, weight: int, pattern: str, cycle: list[str], pickup: bool, vel: int) -> str:
    """`pickup` : le pas 14 est joué comme relance de la basse de l'accord suivant (`bar_end`), sinon attaque ordinaire."""
    hits = steps(pattern)
    if pickup and 14 in hits:
        hits.remove(14)
    rhythm = []
    for i, step in enumerate(hits):
        nxt = hits[i + 1] if i + 1 < len(hits) else (14 if pickup else 16)
        duration = max(1, min(round((nxt - step) * 0.85), 6))
        velocity = vel + (8 if step % 8 == 0 else (-8 if step % 4 else 2))
        rhythm.append(inline(step=step, duration=duration, velocity=velocity))

    def note(d: str) -> str:
        m = re.fullmatch(r"([a-z_]+)([+-]\d)", d)
        return inline(degree=m.group(1), octave=int(m.group(2))) if m else inline(degree=d)

    lines = ["[[accompaniment.bass.templates]]", f"weight = {weight}", f'tag = "{sub}"',
             "rhythm = [" + ", ".join(rhythm) + "]", "cycle = [" + ", ".join(note(d) for d in cycle) + "]"]
    if pickup:
        lines.append("pickup = " + inline(when="bar_end", lead=2, duration=2, velocity=vel + 6))
    return "\n".join(lines)


# ── Comping : motifs par étiquette (MESURÉS : motifs x/. de G2G et de GuitarSet, vélocité moyenne de G2G) ───────────
# (niveau, motif x/., vélocité de base, durée, accents, options). `bossa` : mêmes étiquettes que les douze motifs de 019 (`sparse`, `medium`,
# `dense`), les motifs mesurés s'y ajoutent ; `slow_bossa` : étiquettes propres `slow_bossa_<niveau>`.
COMPING = {
    "bossa": [  # G2G (192 pièces, vélocité 55) : `x...x...x.x...x.` 9,2 %, `x.x...x.x.x...x.` 8 %, `x...x...x.x.....` 5,7 %, `x...............` 5,5 %,
        # `..x...x...x...x.` 5,2 % ; GuitarSet (guitaristes, 36 pièces) : `x...x.x.x.x...x.` 6,6 %, `..x...x.x...x...` 4,7 %, `x...x.....x...x.` 4,6 %
        ("sparse", "x...............", 58, 12, {}, {}),
        ("sparse", "..x...x...x...x.", 56, 3, {}, {}),
        ("sparse", "x...x.....x...x.", 56, 3, {0: 4}, {}),
        ("medium", "x...x...x.x...x.", 58, 3, {0: 4, 14: 6}, {}),
        ("medium", "x.x...x.x.x...x.", 56, 2, {0: 4, 8: 2}, {}),
        ("medium", "x...x...x.x.....", 58, 3, {0: 4}, {}),
        ("dense", "x...x.x.x.x...x.", 60, 2, {0: 4, 6: 4, 14: 6}, {}),
        ("dense", "x.x.x.x...x.x.x.", 58, 2, {0: 4, 14: 4}, {}),
        ("dense", "..x...x.x...x...", 58, 2, {6: 4}, {}),
    ],
    "slow_bossa": [  # G2G (36 pièces, vélocité 58) : `x...x...x.x...x.` 15,5 %, `x.x...x.x.x...x.` 14,5 %, `x.x...x...x...x.` 7,7 %, `..x...x...x...x.` 4,1 %,
        # `x..xx.x.x.x.x.x.` 3,7 % ; LMD : croches `x.x.x.x.x.x.x.x.` (4 pièces)
        ("sparse", "x...............", 56, 12, {}, {}),
        ("sparse", "x.......x.......", 56, 6, {}, {}),
        ("sparse", "..x...x...x...x.", 56, 3, {}, {}),
        ("medium", "x...x...x.x...x.", 58, 3, {0: 4, 14: 6}, {}),
        ("medium", "x.x...x.x.x...x.", 58, 2, {0: 4, 8: 2}, {}),
        ("medium", "x.x...x...x...x.", 58, 2, {0: 4, 14: 6}, {}),
        ("dense", "x..xx.x.x.x.x.x.", 60, 2, {0: 4, 14: 4}, {"ghosts": (3,)}),
        ("dense", "x.x.x.x.x.x.x.x.", 60, 2, {0: 4, 8: 2, 14: 4}, {}),
        ("dense", "x...x.x.x.x...x.", 60, 2, {0: 4, 6: 4, 14: 6}, {}),
    ],
}
COMPING_TAG = {"bossa": "{level}", "slow_bossa": "slow_bossa_{level}"}
COMPING_PHRASES = [  # ([indices relatifs dans les trois motifs du niveau], poids, place)
    ([0, 1], 2, "any"), ([1, 0], 2, "any"), ([2, 0], 1, "any"), ([0, 1, 2, 1], 2, "any"), ([1, 2], 1, "part_end"), ([2, 0], 1, "part_end"),
]
FIRST_MOTIF = 12  # 12 motifs de comping de 019 (indices 0 à 11)
COMPING_HEADER = """  # Sous-styles (021, G2), indices 12 et suivants : trois motifs par niveau (`bossa` : mêmes étiquettes que les motifs de 019 ci-dessus ;
  # `slow_bossa_<niveau>`), motifs x/. les plus vus dans G2G et GuitarSet, vélocité de base = moyenne mesurée de G2G ; coups probabilistes = notes fantômes (métier)."""


def motif(tag: str, pattern: str, vel: int, dur: int, accents: dict[int, int], ghosts: tuple[int, ...] = ()) -> str:
    hits = []
    pas = steps(pattern)
    for i, step in enumerate(pas):
        nxt = pas[i + 1] if i + 1 < len(pas) else 16
        fields = dict(step=step, duration=max(1, min(dur, nxt - step)), velocity=vel + accents.get(step, 2 if step % 4 == 0 else -5))
        fields["direction"] = "down" if step % 4 == 0 else "up"
        if step in ghosts:
            fields["probability"] = 0.6
            fields["velocity"] = max(30, vel - 24)
        if step == 14 and i == len(pas) - 1:
            fields["anticipate"] = True
        hits.append(inline(**fields))
    return f'  {{ tag = "{tag}", hits = [' + ", ".join(hits) + "] },"


# ── Batterie : kit par sous-style (MESURÉ : probabilités par pas de G2G, LMD, PDMX) ──────────────────────────────
# Rôle de la banque → voix du profil. Trois niveaux de densité (seuils de service) ; deux classes de mesure, `hat` (charleston en croches) et
# `ride`, dans la proportion du timekeeper mesuré (G2G : `bossa` 70 / 28 %, `slow_bossa` 43 / 57 %) ; la probabilité d'un coup du timekeeper est
# conditionnelle à sa classe (probabilité par pas / part de la classe), les autres rôles gardent leur probabilité mesurée.
KIT_VOICE = {"kick": "kick", "snare": "snare", "sidestick": "sidestick", "hat_closed": "hat", "hat_pedal": "pedal", "ride": "ride", "tom": "tom_mid"}
KIT_THRESHOLD = {
    0: {"kick": 0.35, "hat_pedal": 0.5, "hat_closed": 0.45, "ride": 0.4},
    1: {"kick": 0.2, "hat_pedal": 0.25, "hat_closed": 0.25, "ride": 0.2, "sidestick": 0.15, "snare": 0.18},
    2: {"kick": 0.12, "hat_pedal": 0.15, "hat_closed": 0.15, "ride": 0.12, "sidestick": 0.1, "snare": 0.12, "tom": 0.06},
}
KIT_SOURCES = {"bossa": {"groove2groove": 2, "lmd": 1, "pdmx": 1}, "slow_bossa": {"groove2groove": 2, "lmd": 1}}
GRID = "4/4 droit (16 pas)"
KIT_CLASS_TAG = {"bossa": {"hat": "hat", "ride": "ride"}, "slow_bossa": {"hat": "slow_bossa_hat", "ride": "slow_bossa_ride"}}
FIRST_PATTERN = 9  # patterns de 019 : 0 à 8
KIT_WEIGHT = {"bossa": 1376, "slow_bossa": 1376}  # poids des phrases ajoutées (celles de 019 : 1 072 + 288 + 16 par densité sous l'étiquette `ride`)
PERCUSSION_HEADER = """# Sous-styles (021, G2) : patterns et phrases de `bossa` (en plus de ceux du GMD, mêmes étiquettes `hat` et `ride`) et de `slow_bossa` (étiquettes
# `slow_bossa_hat`, `slow_bossa_ride`), indices 9 et suivants. Kit : probabilité par pas pondérée des sources directes de la banque (voir
# `harmonium_lab references/styles/bossa_{medium,slow}.json` : Groove2Groove 2, LMD 1, PDMX 1 ; `slow_bossa` : Groove2Groove 2, LMD 1), seuils par
# densité = réglages de service. Écrit par `specs/021-sous-styles/g2/construire.py`."""


def kit_vectors(refs: Path, stem: str, sub: str) -> tuple[dict[str, list[float]], dict[str, float]]:
    data = json.loads((refs / f"{stem}.json").read_text(encoding="utf-8"))
    total = sum(KIT_SOURCES[sub].values())
    out = {role: [0.0] * 16 for role in KIT_VOICE}
    share = {"hat_closed": 0.0, "ride": 0.0}
    for sid, w in KIT_SOURCES[sub].items():
        drums = data["sources"][sid]["drums"]
        by_role = drums["step_probability_by_role"][GRID]
        for role in KIT_VOICE:
            for step, p in enumerate(by_role.get(role, [0.0] * 16)):
                out[role][step] += w * float(p or 0.0) / total
        tk = drums["timekeeper"]
        for role in share:
            share[role] += w * float(tk.get(role, 0.0)) / total
    norm = share["hat_closed"] + share["ride"]
    return out, {"hat": share["hat_closed"] / norm, "ride": share["ride"] / norm}


def kit_hits(vectors: dict[str, list[float]], share: dict[str, float], klass: str, density: int) -> list[dict]:
    keeper = "hat_closed" if klass == "hat" else "ride"
    hits = []
    for role, threshold in KIT_THRESHOLD[density].items():
        if role in ("hat_closed", "ride") and role != keeper:
            continue
        for step, p in enumerate(vectors[role]):
            if role == keeper:
                p = min(1.0, p / share[klass])
            if p >= threshold:
                hit = dict(step=step, voice=KIT_VOICE[role])
                if role == "kick" and step % 4:
                    hit["delta_velocity"] = -20
                if p < 0.9:
                    hit["probability"] = round(p, 2)
                hits.append(hit)
    hits.sort(key=lambda h: (h["step"], h["voice"]))
    return hits


def percussion_block(refs: Path) -> str:
    out = []
    index = FIRST_PATTERN
    ids: dict[tuple[str, int, str], int] = {}
    for sub, stem in (("bossa", "bossa_medium"), ("slow_bossa", "bossa_slow")):
        vectors, share = kit_vectors(refs, stem, sub)
        for density in range(3):
            for klass in ("hat", "ride"):
                hits = kit_hits(vectors, share, klass, density)
                ids[sub, density, klass] = index
                out.append(f"# {index} : {sub}, {klass}, densité {density} (part de la classe : {share[klass]:.2f}).\n[[patterns]]\ndensity = {density}\n"
                           f'tag = "{KIT_CLASS_TAG[sub][klass]}"\nweight = {round(1000 * share[klass])}\nhits = [\n'
                           + "".join("  " + inline(**h) + ",\n" for h in hits) + "]\n")
                index += 1
    for sub in SUBS:
        for density in range(3):
            for klass in ("hat", "ride"):
                p = ids[sub, density, klass]
                for seq, weight in (([p, p], KIT_WEIGHT[sub]), ([p, p, p, p], KIT_WEIGHT[sub] // 4)):
                    out.append(f'[[phrases]]\ndensity = {density}\ntag = "{KIT_CLASS_TAG[sub][klass]}"\nweight = {weight}\npatterns = {seq}\n')
    return "\n".join(out)


# ── Arcs par sous-style ─────────────────────────────────────────────────────────────────────────────────
# (poids, intensité, densité, comping, percussion, breaks, instruments) : mêmes valeurs de métier que `arc.toml` (étiquettes préfixées par sous-style).
def arc_block(name: str, prefix: str, k: float, orchestra: bool, body: tuple[int, int] = (3, 1)) -> str:
    def f(x: float) -> str:
        return scalar(round(min(x * k, 1.6), 2))

    def tg(level: str, weight: int | None = None) -> str:
        tag = f"{prefix}{level}"
        return inline(tag=tag) if weight is None else inline(tag=tag, weight=weight)

    def pf(klass: str, weight: int | None = None) -> str:  # étiquette de batterie : `hat`, `ride`
        tag = f"{prefix}{klass}"
        return inline(tag=tag) if weight is None else inline(tag=tag, weight=weight)

    brushes = ", instruments = { percussion_program = 40 }" if orchestra else ""
    top_instr = ", instruments = { chords_program = 4 }" if orchestra else ""
    fall_instr = "instruments = { percussion_program = 40, chords_program = 24 }\n" if orchestra else ""
    return f"""
[arcs.{name}]
repeat_from = 1

[[arcs.{name}.stages]]
choruses = 1
variants = [
  {{ weight = 3{brushes}, intensity = {f(0.7)}, density = {f(0.6)}, comping = [{tg("sparse", 3)}, {tg("medium", 1)}], percussion = [{pf("hat")}] }},
  {{ weight = 1{brushes}, intensity = {f(0.8)}, density = {f(0.7)}, comping = [{tg("medium")}], percussion = [{pf("hat")}] }},
]

[[arcs.{name}.stages]]
choruses = 2
variants = [
  {{ weight = 2, comping = [{tg("medium", 2)}, {tg("dense", 1)}], percussion = [{pf("ride", body[0])}, {pf("hat", body[1])}], breaks = [{{ start = 9, bars = 1, chance = 0.4, tracks = ["Chords"] }}] }},
  {{ weight = 1, intensity = {f(1.15)}, density = {f(1.1)}, comping = [{tg("dense")}], percussion = [{pf("ride")}], breaks = [{{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }}] }},
]

[[arcs.{name}.stages]]
choruses = 1
variants = [
  {{ {top_instr[2:] + ", " if top_instr else ""}intensity = {f(1.3)}, density = {f(1.3)}, comping = [{tg("dense")}], percussion = [{pf("ride")}], breaks = [{{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }}] }},
]

[[arcs.{name}.fall]]
{fall_instr}intensity = {f(0.6)}
density = {f(0.5)}
comping = [{tg("sparse")}]
percussion = [{pf("hat")}]
breaks = [{{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }}]
"""


# ── Session ─────────────────────────────────────────────────────────────────────────────────────────────
# Tempo en noires par minute (convention du moteur). Sources : Groove2Groove, tempo NOMINAL des styles Band-in-a-Box (bossa : 120 à 190, p10 120,
# p50 140, p90 180 ; lent : 85 à 120, p50 110), LMD (bossa 120–191, p50 129 ; lent 70–105), GuitarSet (guitaristes : 119 à 166, p50 147), RWC (116 à 164),
# GMD (127), WJazzD LATIN (tempo de solo, p10 132, p50 153) ; les plages de 019 (médium 122–132, vif 152–180) sont gardées.
TEMPO = [  # (nom, sous-styles, poids, [bas, haut])
    ("medium", ["bossa"], 2, [122.0, 132.0]),
    ("anime", ["bossa"], 2, [134.0, 150.0]),
    ("vif", ["bossa"], 1, [152.0, 180.0]),
    ("lent", ["slow_bossa"], 3, [90.0, 112.0]),
    ("tres_lent", ["slow_bossa"], 1, [80.0, 90.0]),
]
SOUS_STYLES = [("bossa", 3, 'comping = [{ tag = "sparse" }, { tag = "medium" }, { tag = "dense" }]\npercussion = [{ tag = "ride", weight = 3 }, { tag = "hat" }]\nbass = [{ tag = "bossa" }]\nharmony = [{ tag = "bossa" }]'),
               ("slow_bossa", 1, 'comping = [{ tag = "slow_bossa_sparse" }, { tag = "slow_bossa_medium" }, { tag = "slow_bossa_dense" }]\n'
                'percussion = [{ tag = "slow_bossa_ride", weight = 3 }, { tag = "slow_bossa_hat" }]\nbass = [{ tag = "slow_bossa" }]\nharmony = [{ tag = "slow_bossa" }]')]
KIT = [  # (nom, poids, sous-styles ou None, programme du kit)
    ("standard", 1, None, 0), ("room", 1, None, 8), ("jazz", 2, ["bossa"], 32), ("balais", 2, None, 40),
]
ENERGIE = [  # (nom, poids, sous-styles, intensité, densité)
    ("tres_doux", 1, ["slow_bossa"], 0.75, 0.75),
    ("doux", 1, None, 0.85, 0.8),
    ("moyen", 1, ["bossa"], 1.0, 1.0),
    ("plein", 1, ["bossa"], 1.1, 1.1),
]
# Corps du chorus de l'arc `charleston` : poids (ride, charleston). Groove2Groove donne la pulsation au charleston (70 %) plus qu'au ride (28 %) pour `bossa`,
# le GMD (un batteur) au ride (88 %) : l'arc de 019 (`intime`, ride 3 contre 1) reste, l'arc `charleston` est plus proche des sources de la banque.
CHARLESTON_BODY = (1, 2)
ARC_VARIANTS = [  # (nom, poids, sous-style, arc nommé ou None = arc.toml)
    ("intime", 1, "bossa", None), ("charleston", 2, "bossa", "charleston"), ("orchestre", 1, "bossa", "orchestre"),
    ("lent", 2, "slow_bossa", "slow_bossa"), ("lent_orchestre", 1, "slow_bossa", "slow_bossa_orchestre"),
]


def when(subs) -> str:
    return "" if subs is None else f"when = {{ sous_style = {scalar(list(subs))} }}\n"


TONALITE = [("do", 0), ("re", 2), ("fa", 5), ("sol", 7), ("si_bemol", 10), ("mi_bemol", 3)]
COMPING_TIMBRE = [("nylon", 3, 24), ("acier", 1, 25), ("jazz", 1, 26), ("piano", 1, 0), ("piano_electrique", 1, 4)]
BASSE = [("contrebasse", 3, 32), ("basse_aux_doigts", 2, 33), ("fretless", 1, 35)]
VOICING = [  # Q2 (021) : triades serrées, quartes, structure supérieure et drop 2 (voir `q1-corrections.md`, Q2)
    ("triades", 3, "close_triad"), ("quartes", 2, "fourths"), ("structure_superieure", 2, "upper_structure"), ("drop_2", 1, "drop2"),
]

SESSION_HEADER = """# Habillage par graine (A2) et sous-styles (phase 021, G2). Un tirage par groupe, les groupes se combinent ; deux groupes ne règlent jamais le même
# champ. « New seed » doit s'entendre (D6) : tempo, tonalité, instruments, kit, voicings, registre, énergie et arc changent d'une graine à l'autre, dans
# les bornes du sous-style. Programmes GeneralUser GS (banque 0 : 0 piano, 4 piano électrique Tine, 24 guitare nylon, 25 acier, 26 jazz, 32 contrebasse,
# 33 basse aux doigts, 35 fretless ; kits de la banque 128 : 0 standard, 8 room, 32 jazz, 40 balais).
#
# Groupe exposé à l'hôte : `sous_style` (`bossa`, `slow_bossa`). Il règle les étiquettes de comping, de batterie, de basse et d'harmonie (boucles
# d'accords : une par chorus) ; `tempo`, `kit`, `energie` et `arc` en dépendent (`when`) : chacun garde, pour tout sous-style, au moins une variante
# tirable. Une variante imposée par l'hôte l'emporte même hors de sa condition. `bossa` majoritaire (poids 3 sur 4). Le timbre du comping (groupe
# `comping` : nylon, acier, jazz, piano, piano_electrique) n'est pas exposé : un hôte peut quand même l'imposer par nom (`ForceSessionVariantNamed`).
#
# TEMPO (noires par minute ; banque du labo `bossa_medium.json`, `bossa_slow.json`, règle de classement `bossa_build.py`) : `bossa` 122 à 180
# (Groove2Groove : tempo nominal p10 120, médiane 140, p90 180 ; GuitarSet 119–166 ; LMD médiane 129 ; GMD 127 ; WJazzD LATIN médiane 153), `slow_bossa`
# 80 à 112 (Groove2Groove : 85 à 120, médiane 110 ; LMD : 70 à 105). Tout le reste (tonalités, timbres, kits, voicings, registre, énergie, arcs) est de
# MÉTIER : aucune mesure ne relie une tonalité ou un timbre au style.

exposed = ["sous_style"]
"""

# Arc « orchestre » de 019 pour `bossa` (étiquettes inchangées) : l'orchestration change à chaque frontière de chorus. Chorus 1 aux balais (exposition,
# charleston) ; chorus 2 et 3 : instruments de la session ; sommet : le piano électrique (Tine) prend le comping ; retombée : balais et guitare nylon.
# Mêmes étiquettes, intensités, densités et breaks que `arc.toml` (valeurs de métier).


# Date de dernière modification des sous-styles (`updated`, affichée par le studio) ; à mettre à jour quand l'un change
# (profiles/README.md, « Date d'une variante »).
UPDATED = "2026-12-11"


def group(name: str, rows: list[tuple]) -> list[str]:
    out = []
    for row in rows:
        stamp = f'updated = "{UPDATED}"\n' if name == "sous_style" else ""
        out.append(f'[[variants]]\ngroup = "{name}"\nname = "{row[0]}"\n{stamp}weight = {row[1]}\n' + row[2])
    return out


def session_toml() -> str:
    out = [SESSION_HEADER]
    out += group("sous_style", [(n, w, t + "\n") for n, w, t in SOUS_STYLES])
    out += group("tempo", [(n, w, when(subs) + f"bpm = {scalar(bpm)}\n") for n, subs, w, bpm in TEMPO])
    out += group("tonalite", [(n, 1, f'tonality = {{ key = {k}, mode = "ionian" }}\n') for n, k in TONALITE])
    out += group("comping", [(n, w, f"instruments = {{ chords_program = {p} }}\n") for n, w, p in COMPING_TIMBRE])
    out += group("basse", [(n, w, f"instruments = {{ bass_program = {p} }}\n") for n, w, p in BASSE])
    out += group("kit", [(n, w, when(subs) + f"instruments = {{ percussion_bank = 128, percussion_program = {p} }}\n") for n, w, subs, p in KIT])
    out += group("voicing", [(n, w, f'voicing = "{v}"\n') for n, w, v in VOICING])
    out += group("registre", [("normal", 2, ""), ("grave", 1, "register_octaves = { Chords = -1 }\n")])
    out += group("energie", [(n, w, when(subs) + f"intensity = {scalar(i)}\ndensity = {scalar(d)}\n") for n, w, subs, i, d in ENERGIE])
    out += group("arc", [(n, w, when([sub]) + (f'arc = "{arc}"\n' if arc else "")) for n, w, sub, arc in ARC_VARIANTS])
    out.append(arc_block("charleston", "", 1.0, False, body=CHARLESTON_BODY))
    out.append(arc_block("orchestre", "", 1.0, True))
    out.append(arc_block("slow_bossa", "slow_bossa_", 0.85, False))
    out.append(arc_block("slow_bossa_orchestre", "slow_bossa_", 0.85, True))
    return "\n".join(out)


# Micro-timing du comping (en pas, `performance.tracks.Chords.offsets`) : GuitarSet (guitaristes, 36 pièces) joue la médiane à +7,9 ms de la grille, Groove2Groove
# à +3,9 ms ; l'avance de 019 (−0,09 à −0,11 pas, copiée du ride du GMD : un batteur, pas un guitariste) donnait −12 ms. +0,05 pas = +6 ms à 127 BPM.
CHORDS_OFFSET = 0.05


# ── Insertion dans les fichiers du profil ───────────────────────────────────────────────────────────────

def splice(path: Path, name: str, text: str, before: str | None = None, at_end: bool = False, closing: str | None = None) -> None:
    """Remplace (ou insère) le bloc `# g2:début <name>` … `# g2:fin <name>` de `path` (`before` : motif de la ligne devant laquelle insérer ;
    `at_end` : fin de fichier ; `closing` : motif dont le groupe 1 s'achève à l'endroit d'insertion, fermeture d'un tableau en ligne)."""
    start, end = f"# g2:début {name}", f"# g2:fin {name}"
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
    text = profile.read_text(encoding="utf-8")
    # 1. étiquette `bossa` sur les gabarits de basse de 019 (hors des blocs g2)
    text = re.sub(r'(\[\[accompaniment\.bass\.templates\]\]\nweight = \d+\n)(?!tag = )', r'\1tag = "bossa"\n', text)
    # 2. tempo : le sous-style lent descend sous 104 (min_bpm = 80)
    text = re.sub(r"^min_bpm = [\d.]+$", "min_bpm = 80.0", text, flags=re.M)
    # 3. micro-timing du comping : retard de +0,05 pas (≈ +6 ms à 127 BPM) au lieu de l'avance de 019 (voir CHORDS_OFFSET)
    text = re.sub(r"(\[performance\.tracks\.Chords\]\noffsets = )\[[^\]]*\]", lambda m: m.group(1) + scalar([CHORDS_OFFSET] * 16), text)
    profile.write_text(text, encoding="utf-8")
    templates = BASS_HEADER + "\n" + "\n".join(bass_template(sub, *row) for sub, rows in BASS.items() for row in rows)
    splice(profile, "basse", templates, before=r"^# Approche d'un changement d'accord")
    # 3. motifs de comping dans le tableau `comping = [ … ]`, phrases avant `[accompaniment.chords.spread]`
    motifs, phrases, index = [], [], FIRST_MOTIF
    for sub, rows in COMPING.items():
        first = index
        for level, pattern, vel, dur, accents, opts in rows:
            motifs.append(motif(COMPING_TAG[sub].format(level=level), pattern, vel, dur, accents, **opts))
            index += 1
        for k, level in enumerate(LEVELS):
            for rel, weight, at in COMPING_PHRASES:
                ids = [first + 3 * k + i for i in rel]
                phrases.append(f'  {{ weight = {weight}, tag = "{COMPING_TAG[sub].format(level=level)}", at = "{at}", motifs = {ids} }},')
    splice(profile, "motifs", COMPING_HEADER + "\n" + "\n".join(motifs), closing=r"(^comping = \[\n(?:(?!^\]$).*\n)*)")
    splice(profile, "phrases", "  # Sous-styles (021, G2) : phrases des motifs ajoutés.\n" + "\n".join(phrases), closing=r"(^phrases = \[\n(?:(?!^\]$).*\n)*)")
    # 4. harmonie : banques de boucles (remplace les cinq boucles de 019, étiquetées `bossa` plus bas par le bloc g2)
    text = profile.read_text(encoding="utf-8")
    old = re.compile(r"^\[harmony\.parts\.Grille\]\nkind = \"chord_loop\"\nloops = \[\n.*?^\]\n", re.S | re.M)
    if "# g2:début harmonie" in text:
        splice(profile, "harmonie", harmonie_block())
    else:
        profile.write_text(old.sub(lambda _: "# g2:début harmonie\n" + harmonie_block() + "\n# g2:fin harmonie\n", text, count=1), encoding="utf-8")

    # 5. percussion
    perc = PROFIL / "percussion.toml"
    splice(perc, "patterns", PERCUSSION_HEADER + "\n" + percussion_block(args.refs), before=r"^\[\[phrases\]\]")
    text = perc.read_text(encoding="utf-8")
    text = re.sub(r'(\[\[fills\]\]\ndensity = \d\ntag = "(ride|hat)"\n)(?:tags = .*\n)?', lambda m: m.group(1) + f'tags = ["slow_bossa_{m.group(2)}"]\n', text)
    perc.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
