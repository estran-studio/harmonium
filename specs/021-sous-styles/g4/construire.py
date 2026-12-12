#!/usr/bin/env python3
"""021/G4 : sous-styles du profil `gmd_reggae` (`one_drop`, `rockers`, `steppers`).

Écrit, de façon idempotente, ce que les sous-styles ajoutent au profil distribué :

- `session.toml`    : groupe exposé `sous_style` (tempo couplé par `when`), arcs par sous-style ; les groupes d'habillage de
                      019 (tonalité, instruments, kit, voicing, registre, énergie) sont conservés tels quels ;
- `profile.toml`    : bornes de tempo, gabarits de basse, motifs et phrases de comping (blocs `# g4:début` / `# g4:fin`) ;
- `percussion.toml` : patterns, phrases et relances de batterie par sous-style ;
- `arc.toml`        : étiquettes du sous-style `steppers` (arc par défaut).

Les valeurs viennent du labo (`harmonium_lab/references/styles/reggae_<sous_style>.json` et `reggae-motifs.json`, lecture seule ;
`make reggae-measures`) : probabilités par pas de chaque rôle de batterie **source par source**, motifs x/. de basse et de comping,
tempos. Ce que le labo ne mesure pas (vélocités de kit, voicings, instruments, arcs, poids de tirage des sous-styles) est écrit en
règle de métier, dit comme tel dans les commentaires et le README du profil (principe VII).

    python3 specs/021-sous-styles/g4/construire.py --refs <labo>/references/styles
"""

from __future__ import annotations

import argparse
import json
import re
import statistics
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PROFIL = ROOT / "profiles" / "gmd_reggae"
SUBS = ("one_drop", "rockers", "steppers")
# Date de dernière modification des sous-styles (`updated`, affichée par le studio) ; à mettre à jour quand l'un change
# (profiles/README.md, « Date d'une variante »).
UPDATED = "2026-12-11"
LEVELS = ("sparse", "medium", "dense")
GRID = "4/4 droit (16 pas)"
DEFAULT_SUB = "steppers"   # ses étiquettes ne sont pas préfixées : l'arc par défaut (`arc.toml`) est le sien


# ── Format TOML ──────────────────────────────────────────────────────────────────────────────────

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
    return [i for i, c in enumerate(pattern) if c == "x"]


def prefix(sub: str) -> str:
    return "" if sub == DEFAULT_SUB else f"{sub}_"


# ── Lecture du labo ──────────────────────────────────────────────────────────────────────────────

class Refs:
    def __init__(self, directory: Path) -> None:
        self.sub = {s: json.loads((directory / f"reggae_{s}.json").read_text(encoding="utf-8")) for s in SUBS}
        self.motifs = json.loads((directory / "reggae-motifs.json").read_text(encoding="utf-8"))["groupes"]

    def drum_sources(self, sub: str) -> dict[str, dict[str, list[float]]]:
        """Sources de batterie d'un sous-style (vecteurs de probabilité par pas et par rôle) : fiabilité au moins « juste », plus le GMD
        (seul jeu humain, 2 fichiers, 2 batteurs). Jamais sommées : chaque source donne ses propres patterns."""
        out = {}
        for source, data in sorted(self.sub[sub]["sources"].items()):
            drums = data.get("drums")
            if not drums:
                continue
            if drums["reliability"] == "peu" and source != "gmd":
                continue
            out[source] = {role: [float(x or 0.0) for x in v] for role, v in drums["step_probability_by_role"][GRID].items()}
        return out

    def tempo(self, sub: str) -> tuple[float, float, dict]:
        """Plage de tempo : du centile 10 moyen au plus haut tempo médian des sources de la batterie du sous-style (≥ « juste »). Le centile 90
        n'est pas pris : une séquence d'une source dépasse les autres de 20 à 30 BPM (Dubroom compte parfois le one drop à la blanche)."""
        used = {s: t for s, t in self.sub[sub]["tempo_sources"].items()
                if self.sub[sub]["sources"][s].get("drums", {}).get("reliability") in ("juste", "assez")}
        lo = statistics.mean(t["p10"] for t in used.values())
        hi = max(t["p50"] for t in used.values())
        return round(lo), round(hi), used


# ── Batterie ─────────────────────────────────────────────────────────────────────────────────────
# Rôle de la banque → voix du profil (`percussion.toml`) ; seuils de probabilité par pas selon la densité (réglages de service : 0 =
# le timekeeper seul, 1 = l'ossature, 2 = notes fantômes). Un coup sous 0,9 joue avec sa probabilité mesurée (tirage sans état).
VOICE = {"kick": "kick", "hat_closed": "hat", "hat_open": "open", "hat_pedal": "pedal", "sidestick": "sidestick", "snare": "snare"}
THRESHOLD = {
    0: {"hat_closed": 0.35},
    1: {"hat_closed": 0.25, "kick": 0.15, "snare": 0.2, "sidestick": 0.15, "hat_open": 0.1},
    2: {"hat_closed": 0.15, "kick": 0.08, "snare": 0.1, "sidestick": 0.08, "hat_open": 0.06, "hat_pedal": 0.2},
}
PHRASE_WEIGHT = 120   # poids total des phrases de chaque source (les sources pèsent autant)


def drum_hits(vectors: dict[str, list[float]], density: int) -> list[dict]:
    hits = []
    for role, threshold in THRESHOLD[density].items():
        for step, p in enumerate(vectors.get(role, [0.0] * 16)):
            if p >= threshold:
                hit = dict(step=step, voice=VOICE[role])
                if p < 0.9:
                    hit["probability"] = round(p, 2)
                hits.append(hit)
    hits.sort(key=lambda h: (h["step"], h["voice"]))
    return hits


MOTIF_ROLES = {"K": "kick", "S": "snare", "X": "sidestick", "H": "hat_closed", "O": "hat_open"}   # R (ride) : pas de voix dans le profil
GHOST_MAX = 0.5   # un coup absent du motif entre dans la densité 2 s'il joue de 0,05 à 0,5 des mesures de la source (jamais de coup certain)


def motif_hits(pattern: str, vectors: dict[str, list[float]], density: int) -> list[dict]:
    """Un motif de mesure (`K….|S….|X….|H….|O….|R….`, labo) : densité 0 le timekeeper (charleston fermée), 1 le motif, 2 le motif et les coups fantômes
    de la source (probabilités par pas, hors de ce que le motif joue déjà)."""
    parts = {part[0]: [i for i, c in enumerate(part[1:]) if c == "x"] for part in pattern.split("|")}
    hits = []
    for tag, role in MOTIF_ROLES.items():
        if density == 0 and tag != "H":
            continue
        hits += [dict(step=step, voice=VOICE[role]) for step in parts.get(tag, [])]
    if density == 2:
        have = {(h["step"], h["voice"]) for h in hits}
        for tag, role in MOTIF_ROLES.items():
            for step, p in enumerate(vectors.get(role, [0.0] * 16)):
                if 0.05 <= p <= GHOST_MAX and (step, VOICE[role]) not in have:
                    hits.append(dict(step=step, voice=VOICE[role], probability=round(p, 2)))
    hits.sort(key=lambda h: (h["step"], h["voice"]))
    return hits


def percussion_block(refs: Refs) -> str:
    out = []
    n = 0
    for sub in SUBS:
        sources = refs.drum_sources(sub)
        motifs = refs.motifs[sub]["drums_by_source"]
        groups = []   # (source, densité) -> indices ; une source = des motifs (poids = part des mesures qu'ils couvrent) et le pattern probabiliste (le reste)
        for source, vectors in sources.items():
            rows = [r for r in motifs.get(source, []) if r["share"] >= MOTIF_MIN_SHARE][:MOTIF_TOP]
            cover = min(1.0, sum(r["share"] for r in rows))
            weight_motifs = round(PHRASE_WEIGHT * cover) if rows else 0
            index: dict[tuple, int] = {}
            for density in range(3):
                kinds = [("m", i, r) for i, r in enumerate(rows)] + [("v", None, None)]
                for kind, i, r in kinds:
                    hits = drum_hits(vectors, density) if kind == "v" else motif_hits(r["pattern"], vectors, density)
                    label = f"motif {r['pattern']} (part {r['share']:.1%} des mesures de la source, {r['pieces']} pièces)" if kind == "m" else "probabilités par pas"
                    index[kind, i, density] = n
                    out.append(f"# {n} : {sub}, source {source}, densité {density}, {label}.\n[[patterns]]\ndensity = {density}\ntag = \"{sub}\"\nweight = 1\nhits = [\n"
                               + "".join("  " + inline(**h) + ",\n" for h in hits) + "]\n")
                    n += 1
            groups.append((source, rows, weight_motifs, index))
        for source, rows, weight_motifs, index in groups:
            total = sum(r["share"] for r in rows) or 1.0
            for density in range(3):
                phrases = [([index["v", None, density]] * 4, PHRASE_WEIGHT - weight_motifs if rows else PHRASE_WEIGHT)]
                for i, r in enumerate(rows):
                    w = weight_motifs * r["share"] / total
                    ids = index["m", i, density]
                    phrases.append(([ids] * 4, max(1, round(0.7 * w))))
                    phrases.append(([ids] * 2, max(1, round(0.3 * w))))
                for ids, weight in phrases:
                    if weight > 0:
                        out.append(f'[[phrases]]\ndensity = {density}\ntag = "{sub}"\nweight = {weight}\npatterns = {ids}\n')
    return "\n".join(out)


MOTIF_MIN_SHARE = 0.03   # part minimale d'un motif dans les mesures de sa source (labo : DRUM_MIN_SHARE)
MOTIF_TOP = 4


# ── Basse : gabarits par sous-style (MESURÉS : motifs x/. vus dans au moins trois pièces, parts moyennes par source) ──────────────────
BASS_TOP = 8
BASS_MIN_SHARE = 0.015
# Le motif d'une mesure ne dit pas les hauteurs : fondamentale, sauf si la quinte l'emporte au pas (mesuré : degré de chaque pas).
BASS_VELOCITY = (100, 92, 84)     # temps 1 et 3, autres temps, croches : réglage de service (les vélocités des sources sont saturées)


def bass_template(sub: str, weight: int, row: dict) -> str:
    pattern = row["pattern"]
    hits = steps(pattern)
    rhythm, cycle = [], []
    for i, step in enumerate(hits):
        nxt = hits[i + 1] if i + 1 < len(hits) else 16
        measured = (row["steps"][str(step)]["dur_steps"] or 2)
        duration = max(1, min(round(measured), nxt - step, 8))
        vel = BASS_VELOCITY[0] if step % 8 == 0 else BASS_VELOCITY[1] if step % 4 == 0 else BASS_VELOCITY[2]
        rhythm.append(inline(step=step, duration=duration, velocity=vel))
        degrees = row["steps"][str(step)]["degrees"]
        cycle.append(inline(degree="fifth" if degrees.get("fifth", 0) > degrees.get("root", 0) else "root"))
    share = row["share"]
    return "\n".join([f"# {sub} : {pattern} (part {share:.1%}, {row['pieces']} pièces ; sources {', '.join(f'{s} {v:.0%}' for s, v in row['share_by_source'].items() if v >= 0.01)})",
                      "[[accompaniment.bass.templates]]", f"weight = {weight}", f'tag = "{sub}"',
                      "rhythm = [" + ", ".join(rhythm) + "]", "cycle = [" + ", ".join(cycle) + "]", ""])


def bass_block(refs: Refs) -> str:
    out = ["""# Sous-styles (021, G4) : gabarits de basse par étiquette de sous-style. Motifs x/. d'une mesure vus dans au moins trois pièces du
# sous-style (classé par la grosse caisse, labo `reggae-motifs.json`), poids = part moyenne par source (une source de beaucoup de
# séquences ne pèse pas plus qu'une autre) ; hauteur = fondamentale, quinte là où elle l'emporte au pas ; durée = durée mesurée ;
# vélocité : règle de métier (les vélocités des sources sont séquencées et saturées). Écrits par `specs/021-sous-styles/g4/construire.py`.
"""]
    for sub in SUBS:
        rows = [r for r in refs.motifs[sub]["bass"] if r["share"] >= BASS_MIN_SHARE][:BASS_TOP]
        total = sum(r["share"] for r in rows)
        for r in rows:
            out.append(bass_template(sub, max(1, round(100 * r["share"] / total)), r))
    return "\n".join(out)


# ── Comping : motifs par sous-style et par niveau ────────────────────────────────────────────────
COMP_TOP = 12
COMP_MIN_SHARE = 0.012
COMP_MIN_PER_LEVEL = 2
# Vélocité : règle de métier (accents de Q0 : « et » des pas 6 et 14 appuyés, temps plus légers) ; direction : « up » sur les contretemps (skank),
# « down » sur les temps (les coups des temps 2 et 4 de Q1).
def level_of(attacks: int) -> str:
    return "sparse" if attacks <= 3 else "medium" if attacks <= 7 else "dense"


def comp_hit(step: int, nxt: int, measured: float | None) -> dict:
    duration = max(1, min(round(measured or 2), nxt - step, 4))
    if step in (6, 14):
        velocity, direction = 89, "up"
    elif step % 4 == 2:
        velocity, direction = 83, "up"
    elif step % 4 == 0:
        velocity, direction = 68, "down"
    else:
        velocity, direction = 56, "up"
    return dict(step=step, duration=duration, velocity=velocity, direction=direction)


def comp_motif(sub: str, tag: str, weight: int, row: dict) -> str:
    pas = steps(row["pattern"])
    hits = []
    for i, step in enumerate(pas):
        nxt = pas[i + 1] if i + 1 < len(pas) else 16
        hits.append(inline(**comp_hit(step, nxt, row["steps"][str(step)]["dur_steps"])))
    voice = ", ".join(f"{k} {v}" for k, v in sorted(row["voice"].items(), key=lambda kv: -kv[1]))
    origin = "" if row["origin"] == sub else f" ; EMPRUNTÉ à {row['origin']} (pas assez de pièces à ce niveau dans {sub})"
    return (f"  # {tag} : {row['pattern']} (part {row['share']:.1%}, {row['pieces']} pièces ; voix : {voice}){origin}\n"
            f'  {{ weight = {weight}, tag = "{tag}", hits = [' + ", ".join(hits) + "] },")


def comping_levels(refs: Refs, sub: str) -> dict[str, list[dict]]:
    """Motifs de comping du sous-style par niveau (nombre d'attaques). Un niveau sans assez de motifs vus dans ce sous-style emprunte ceux
    des autres sous-styles du style (même niveau, parts les plus fortes) : la source n'a pas assez de pièces à ce niveau, le style les a."""
    levels: dict[str, list[dict]] = {lv: [] for lv in LEVELS}
    for r in [r for r in refs.motifs[sub]["comp"] if r["share"] >= COMP_MIN_SHARE][:COMP_TOP]:
        levels[level_of(len(steps(r["pattern"])))].append(dict(r, origin=sub))
    for lv, rs in levels.items():
        if len(rs) >= COMP_MIN_PER_LEVEL:
            continue
        borrowed = [dict(r, origin=other) for other in SUBS if other != sub for r in refs.motifs[other]["comp"]
                    if r["share"] >= COMP_MIN_SHARE and level_of(len(steps(r["pattern"]))) == lv and all(r["pattern"] != x["pattern"] for x in rs)]
        borrowed.sort(key=lambda r: -r["share"])
        rs += borrowed[: COMP_MIN_PER_LEVEL + 1 - len(rs)]
        assert len(rs) >= COMP_MIN_PER_LEVEL, f"{sub} : niveau {lv} avec {len(rs)} motif(s) mesuré(s)"
    return levels


def comping_blocks(refs: Refs) -> tuple[str, str]:
    motifs, phrases, index = [], [], 0
    for sub in SUBS:
        levels = comping_levels(refs, sub)
        for lv in LEVELS:
            tag = f"{prefix(sub)}{lv}"
            rows = levels[lv]
            total = sum(r["share"] for r in rows)
            first = index
            for r in rows:
                motifs.append(comp_motif(sub, tag, max(1, round(100 * r["share"] / total)), r))
                index += 1
            ids = list(range(first, index))
            a, b = ids[0], ids[1]
            c = ids[2] if len(ids) > 2 else a
            for weight, seq, at in ((3, [a, a, b, a], "any"), (3, [a, b, a, c], "any"), (2, [a, b], "any"), (2, [b, a], "part_end"), (1, [c, a, b, a], "any")):
                phrases.append(f'[[accompaniment.chords.phrases]]\nweight = {weight}\ntag = "{tag}"\n'
                               + (f'at = "{at}"\n' if at != "any" else "") + f"motifs = {seq}\n")
    return "\n".join(motifs), "\n".join(phrases)


# ── Arcs : un arc par sous-style (étiquettes de comping et de batterie propres) ──────────────────────────────────────
def arc_stages(name: str, sub: str, header: str) -> str:
    """Arcs de 019 (valeurs de service, `arc.toml` et `session.toml`) avec les étiquettes du sous-style."""
    p = prefix(sub)

    def lv(level: str, weight: int | None = None) -> str:
        return inline(tag=f"{p}{level}") if weight is None else inline(tag=f"{p}{level}", weight=weight)

    perc = f"percussion = [{inline(tag=sub)}]"
    if name == "defaut":
        return f"""{header}
[[{{S}}stages]]
choruses = 1
variants = [
  {{ weight = 3, intensity = 0.65, density = 0.9, comping = [{lv("sparse", 3)}, {lv("medium", 1)}], {perc} }},
  {{ weight = 1, intensity = 0.75, density = 1.0, comping = [{lv("medium")}], {perc} }},
]

[[{{S}}stages]]
choruses = 2
variants = [
  {{ weight = 2, comping = [{lv("medium", 2)}, {lv("dense", 1)}], {perc} }},
  {{ weight = 1, intensity = 1.2, density = 1.2, comping = [{lv("dense")}], {perc}, breaks = [{{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }}] }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 1.4, density = 1.4, comping = [{lv("dense")}], {perc}, breaks = [{{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }}] }},
]

[[{{S}}fall]]
intensity = 0.5
density = 0.5
comping = [{lv("sparse")}]
{perc}
breaks = [{{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }}]
"""
    if name == "orchestre":
        return f"""{header}
[[{{S}}stages]]
choruses = 1
variants = [
  {{ weight = 1, intensity = 0.65, density = 0.9, comping = [{lv("sparse", 3)}, {lv("medium", 1)}], {perc}, instruments = {{ chords_program = 28 }} }},
]

[[{{S}}stages]]
choruses = 2
variants = [
  {{ weight = 2, comping = [{lv("medium", 2)}, {lv("dense", 1)}], {perc} }},
  {{ weight = 1, intensity = 1.1, density = 1.1, comping = [{lv("dense")}], {perc} }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 1.4, density = 1.4, comping = [{lv("dense")}], {perc}, instruments = {{ chords_program = 16 }}, breaks = [{{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }}] }},
]

[[{{S}}fall]]
intensity = 0.5
density = 0.5
comping = [{lv("sparse")}]
{perc}
instruments = {{ chords_program = 28 }}
breaks = [{{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }}]
"""
    if name == "direct":
        return f"""{header}
[[{{S}}stages]]
choruses = 2
variants = [
  {{ weight = 2, intensity = 0.9, comping = [{lv("medium", 2)}, {lv("dense", 1)}], {perc} }},
  {{ weight = 1, intensity = 1.0, comping = [{lv("medium")}], {perc} }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 1.25, density = 1.25, comping = [{lv("dense")}], {perc}, breaks = [{{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }}] }},
]

[[{{S}}fall]]
intensity = 0.8
density = 0.7
comping = [{lv("medium")}]
{perc}
breaks = [{{ start = -1, bars = 1, tracks = ["Chords", "Bass"], keep_steps = [0] }}]
"""
    if name == "montee":
        return f"""{header}
[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 0.55, density = 0.8, comping = [{lv("sparse")}], {perc} }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 0.8, density = 1.0, comping = [{lv("medium")}], {perc} }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 1.0, density = 1.1, comping = [{lv("medium", 2)}, {lv("dense", 1)}], {perc} }},
]

[[{{S}}stages]]
choruses = 1
variants = [
  {{ intensity = 1.3, density = 1.3, comping = [{lv("dense")}], {perc}, instruments = {{ chords_program = 16 }} }},
]

[[{{S}}fall]]
intensity = 0.45
density = 0.5
comping = [{lv("sparse")}]
{perc}
instruments = {{ chords_program = 28 }}
breaks = [{{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }}]
"""
    raise ValueError(name)


ARCS = ("defaut", "orchestre", "direct", "montee")
ARC_WEIGHT = {"defaut": 3, "orchestre": 2, "direct": 1, "montee": 1}


def arc_name(arc: str, sub: str) -> str:
    return f"{arc}_{sub}"


def named_arc(arc: str, sub: str) -> str:
    name = arc_name(arc, sub)
    text = arc_stages(arc, sub, f"[arcs.{name}]\nrepeat_from = 1\n")
    return text.replace("{S}", f"arcs.{name}.")


ARC_TOML_HEADER = """# Arc de gmd_reggae sur plusieurs chorus (A3), sous-style `steppers` : valeurs de service, aucune mesure de corpus (le GMD donne
# des grooves de 30 à 40 mesures, pas la forme d'un morceau). Les deux autres sous-styles ont leurs arcs nommés dans `session.toml`
# (mêmes valeurs, étiquettes de comping et de batterie propres). Quatre chorus de la forme :
#   1      exposition : comping clairsemé (tenue, blanches), ossature de batterie, doux ;
#   2-3    corps : comping médian ou dense, intensité du profil ; la variante forte plus fort, avec un break
#          d'une mesure avant le chorus suivant (accords et basse se taisent, la batterie continue) ;
#   4      retombée (`fall`, nombre de chorus connu) : clairsemé, stop-time sur les deux dernières mesures ;
# au-delà (plus de quatre chorus ou set sans fin) : le sommet (plus fort, stop-time une fois sur deux), puis le corps
# et le sommet en boucle.
repeat_from = 1
"""


# ── Session ──────────────────────────────────────────────────────────────────────────────────────
SOUS_STYLES = [  # (nom, poids) : règle de métier (aucune source ne donne la part de chaque sous-style)
    ("one_drop", 3), ("rockers", 3), ("steppers", 2),
]


def kept_blocks(text: str) -> str:
    """Blocs `[[variants]]` d'habillage de 019 (tonalité, instruments, kit, voicing, registre, énergie), conservés tels quels."""
    blocks = re.split(r"(?m)^(?=\[\[variants\]\]$)", text)
    keep = []
    for block in blocks:
        if not block.startswith("[[variants]]"):
            continue
        group = re.search(r'^group = "(\w+)"', block, re.M).group(1)
        if group in ("sous_style", "tempo", "arc"):
            continue
        keep.append(block.split("\n[arcs.")[0].rstrip("\n") + "\n")
    return "\n".join(keep)


def session_toml(refs: Refs, current: str) -> str:
    out = ["""# Habillage par graine de `gmd_reggae` (A2 ; phase 019, R2-styles) et sous-styles (phase 021, G4) : un tirage par groupe, les groupes se
# combinent ; deux groupes ne règlent jamais le même champ. GÉNÉRÉ par `specs/021-sous-styles/g4/construire.py` (les groupes
# d'habillage de 019 sont conservés tels quels) depuis `specs/019-bibliotheque-accompagnements/r2-styles/habillage.py` et les mesures du labo.
#
# Groupe exposé à l'hôte : `sous_style` (`one_drop`, `rockers`, `steppers`), défini par l'endroit où tombe la grosse caisse (labo :
# `reggae_build.py`, `references/styles/reggae-sous-styles.json`) : `one_drop` : pas de grosse caisse sur le temps 1, grosse caisse et
# cross-stick sur le 3 ; `rockers` : grosse caisse sur les temps 1 et 3 ; `steppers` : grosse caisse à chaque noire. `roots` et `dancehall`
# ne sont pas séparés (aucune source ne les étiquette). Le sous-style règle les étiquettes de comping, de batterie et de basse ; `tempo`
# et `arc` en dépendent (`when`) : chacun garde, pour tout sous-style, au moins une variante tirable. Une variante imposée par l'hôte
# l'emporte même hors de sa condition. Le tempo de l'hôte (`SetBpm`), son swing et son `[fixed_tonality]` gagnent sur la variante.
#
# Ce qui vient des sources : les plages de tempo (centile 10 moyen et plus haut tempo médian des sources) et le swing léger (rapport médian
# des fichiers `swing` du GMD). Les poids des sous-styles, les tonalités courantes du style, les instruments, kits, familles de voicings,
# registre, énergie et arcs sont des règles de métier (aucun corpus distribuable ne les mesure, décision F3). Programmes General MIDI
# (0-based) de GeneralUser GS, banque 0 ; kits de la banque 128 : 0 standard, 8 room, 16 power, 24 electronic, 25 808/909. Aucune zone Odin (D1).

exposed = ["sous_style"]
"""]
    for name, weight in SOUS_STYLES:
        p = prefix(name)
        tg = ", ".join(inline(tag=f"{p}{lv}") for lv in LEVELS)
        out.append(f"""[[variants]]
group = "sous_style"
name = "{name}"
updated = "{UPDATED}"
weight = {weight}
comping = [{tg}]
percussion = [{inline(tag=name)}]
bass = [{inline(tag=name)}]
""")
    out.append("# Tempo : plage de BPM (noires) par sous-style = du centile 10 moyen au plus haut tempo médian des sources de batterie du sous-style (labo ; le centile 90, tiré par une séquence, est écarté).\n")
    for name, _ in SOUS_STYLES:
        lo, hi, _used = refs.tempo(name)
        out.append(f'[[variants]]\ngroup = "tempo"\nname = "{name}"\nwhen = {{ sous_style = ["{name}"] }}\nbpm = [{lo:.1f}, {hi:.1f}]\n')
    out.append(kept_blocks(current))
    out.append("# Arc : l'arc par défaut (`arc.toml`, sous-style `steppers`), « orchestre » (comping de programmes différents d'un chorus à l'autre), « direct »\n"
               "# (pas d'exposition) et « montee » (un cran par chorus), pour chaque sous-style (étiquettes de comping et de batterie propres).\n")
    for name, _ in SOUS_STYLES:
        for arc in ARCS:
            arc_line = "" if (arc == "defaut" and name == DEFAULT_SUB) else f'arc = "{arc_name(arc, name)}"\n'
            out.append(f'[[variants]]\ngroup = "arc"\nname = "{arc_name(arc, name)}"\nweight = {ARC_WEIGHT[arc]}\nwhen = {{ sous_style = ["{name}"] }}\n{arc_line}')
    for name, _ in SOUS_STYLES:
        for arc in ARCS:
            if arc == "defaut" and name == DEFAULT_SUB:
                continue
            out.append(named_arc(arc, name))
    return "\n".join(out)


def arc_toml() -> str:
    text = arc_stages("defaut", DEFAULT_SUB, "").replace("{S}", "")
    return ARC_TOML_HEADER + text


# ── Insertion dans les fichiers du profil ────────────────────────────────────────────────────────

def splice(path: Path, name: str, text: str, region: tuple[str, str] | None = None, before: str | None = None) -> None:
    """Remplace (ou insère) le bloc `# g4:début <name>` … `# g4:fin <name>` de `path`. Première insertion : `region` = (regex de la
    première ligne remplacée, regex de la première ligne conservée après), ou `before` (regex de la ligne devant laquelle insérer)."""
    start, end = f"# g4:début {name}", f"# g4:fin {name}"
    lines = path.read_text(encoding="utf-8").split("\n")
    block = [start, *text.rstrip().split("\n"), end]
    if start in lines:
        i, j = lines.index(start), lines.index(end) + 1
    elif region is not None:
        i = next(k for k, line in enumerate(lines) if re.search(region[0], line))
        j = next(k for k in range(i + 1, len(lines)) if re.search(region[1], lines[k]))
        block.append("")
    else:
        assert before is not None
        i = j = next(k for k, line in enumerate(lines) if re.search(before, line))
        block.append("")
    path.write_text("\n".join(lines[:i] + block + lines[j:]), encoding="utf-8")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--refs", type=Path, required=True, help="harmonium_lab/references/styles (lecture seule)")
    args = ap.parse_args()
    refs = Refs(args.refs)

    current = (PROFIL / "session.toml").read_text(encoding="utf-8")
    (PROFIL / "session.toml").write_text(session_toml(refs, current), encoding="utf-8")
    (PROFIL / "arc.toml").write_text(arc_toml(), encoding="utf-8")

    profile = PROFIL / "profile.toml"
    lows = [refs.tempo(s) for s in SUBS]
    min_bpm, max_bpm = min(t[0] for t in lows), max(t[1] for t in lows)
    default_bpm = round(statistics.mean((t[0] + t[1]) / 2 for t in lows))
    text = profile.read_text(encoding="utf-8")
    text = re.sub(r"^(?:# tempo des 2 fichiers .*\n|# Tempo \(021, G4\).*\n)default_bpm = .*\nmin_bpm = .*\nmax_bpm = .*$",
                  f"# Tempo (021, G4) : plage des trois sous-styles (`session.toml`, du centile 10 moyen au plus haut tempo médian des sources de batterie\n"
                  f"# de chacun ; labo `reggae_<sous_style>.json`) ; défaut = moyenne des milieux de plage.\n"
                  f"default_bpm = {default_bpm:.1f}\nmin_bpm = {min_bpm:.1f}\nmax_bpm = {max_bpm:.1f}", text, count=1, flags=re.M)
    assert f"max_bpm = {max_bpm:.1f}" in text
    profile.write_text(text, encoding="utf-8")

    splice(profile, "basse", "motifs = []\n\n" + bass_block(refs), region=(r"^motifs = \[", r"^\[accompaniment\.chords\]"))
    motifs, phrases = comping_blocks(refs)
    splice(profile, "motifs", "comping = [\n" + motifs + "\n]", region=(r"^comping = \[", r"^\[accompaniment\.chords\.spread\]"))
    splice(profile, "phrases", phrases, region=(r"^\[\[accompaniment\.chords\.phrases\]\]", r"^\[instruments\]"))

    perc = PROFIL / "percussion.toml"
    text = perc.read_text(encoding="utf-8")
    body = text[text.index("low_note = "):]                      # réglages et voix de 019 (kit GeneralUser GS, vélocités de voix)
    voices = body[: min(i for i in (body.find("# g4:début patterns"), body.find("# 0 : "), body.find("[[patterns]]")) if i >= 0)]
    fills = re.search(r"^\[\[fills\]\]$", text, re.M)
    fills_text = text[fills.start():] if fills else ""
    fills_text = re.sub(r'^tag = "hat"\n', f'tag = "{SUBS[0]}"\ntags = {scalar(list(SUBS[1:]))}\n', fills_text, flags=re.M)
    perc.write_text(PERCUSSION_HEADER + voices.rstrip("\n") + "\n\n# g4:début patterns\n" + percussion_block(refs).rstrip("\n") + "\n# g4:fin patterns\n\n"
                    + FILLS_HEADER + fills_text, encoding="utf-8")


PERCUSSION_HEADER = """# Batterie du profil `gmd_reggae` par sous-style (phase 021, G4) : GÉNÉRÉ par `specs/021-sous-styles/g4/construire.py` depuis les mesures du
# labo (`references/styles/reggae_<sous_style>.json`, `make reggae-measures`). Les patterns de 019 (groupes de timekeeper du GMD, deux
# fichiers) sont remplacés : le GMD n'est plus qu'une source parmi d'autres (voir plus bas) et les relances restent celles du GMD.
# Un pattern = les probabilités par pas de chaque rôle de **une source** pour **un sous-style** (grosse caisse, caisse claire, cross-stick,
# charleston fermée et ouverte ; seuils par densité : 0 le timekeeper, 1 l'ossature, 2 les notes fantômes ; un coup sous 0,9 joue avec sa
# probabilité mesurée, tirage sans état). Les sources ne sont jamais sommées : chaque phrase (2 ou 4 mesures) tient les patterns d'une seule
# source, la graine tire la source. Sources par sous-style : Dubroom (CC BY-NC-SA, séquences), Groove2Groove (CC BY-NC, Band-in-a-Box),
# Lakh MIDI Dataset (LMD), le GMD (CC BY 4.0) pour `steppers` ; seules des probabilités agrégées entrent dans le profil. Vélocités des voix :
# celles de 019 (niveau de service : celles des sources séquencées sont saturées). Rien n'est joué à la ride, au crash ni aux toms
# (voix absentes du profil, rôles marginaux dans les sources).

"""
FILLS_HEADER = """# `[[fills]]` : relances de 1 mesure du GMD (16 fichiers `fill`, moyenne seuillée des fichiers, 019), communes aux trois sous-styles ;
# `fills_none_weight` : valeur de service.

"""

if __name__ == "__main__":
    main()
