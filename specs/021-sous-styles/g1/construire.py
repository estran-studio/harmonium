#!/usr/bin/env python3
"""021/G1 : banques de boucles d'accords étiquetées de `gmd_funk` et `gmd_blues_shuffle`, et groupe de session `grille`.

    python3 specs/021-sous-styles/g1/construire.py [--profiles profiles]

Réécrit, entre les marqueurs `# g1:début <nom>` / `# g1:fin <nom>` (insérés au premier passage), :
- `profile.toml` : les boucles de `[harmony.parts.<partie>]` (une étiquette par boucle) ;
- `session.toml` : `exposed = ["grille"]` et les variantes du groupe `grille`, qui règlent les étiquettes d'harmonie (`harmony = [{ tag, weight }]`).

Idempotent. Les boucles sont écrites en degrés relatifs (demi-tons au-dessus de la tonique) et en **mesures** : la durée en pas
vient de `steps_per_bar` (16 pour le funk, 12 pour le blues) ; une durée qui ne tombe pas sur `steps_per_chord` est refusée.
Les valeurs (poids, formes) viennent de `harmonium_lab references/styles/harmonie/` (formes_blues.json, funk.json, blues_shuffle.json) et de
règles de métier documentées dans `specs/021-sous-styles/g1-harmonie-funk-blues.md`.
"""

from __future__ import annotations

import argparse
import re
from pathlib import Path

# Date de dernière modification des variantes du groupe `grille` (`updated`, affichée par le studio) ; à mettre à jour quand une grille change
# (profiles/README.md, « Date d'une variante »).
UPDATED = "2026-12-11"
DEG = {"I": 0, "bII": 1, "II": 2, "bIII": 3, "III": 4, "IV": 5, "bV": 6, "V": 7, "bVI": 8, "VI": 9, "bVII": 10, "VII": 11}
Chord = tuple[str, str, float]  # (degré, qualité, mesures)


def rep(n: int, *chords: Chord) -> list[Chord]:
    return [c for _ in range(n) for c in chords]


# ── Funk : seize mesures, un créneau de quatre pas (une noire) ─────────────────────────────────────────────────────────
# Un accord par mesure ou par deux mesures ; le vamp à deux accords alterne à la mesure (WJazzD FUNK : médiane 1,0 changement par mesure,
# 68 % des fenêtres de huit mesures en vamp) ; un accord seul pendant seize mesures reste rare (LMD : aucune pièce entière en vamp).
FUNK = {
    "part": "Grille", "steps_per_bar": 16, "steps_per_chord": 4, "bars": 16,
    "loops": [
        # tag, poids, commentaire, accords
        ("vamp_un", 1, "Vamp sur un accord de neuvième : seize mesures de I9.", [("I", "9", 16)]),
        ("vamp_un", 1, "Vamp sur un accord mineur de septième : seize mesures de Im7.", [("I", "m7", 16)]),
        ("vamp", 3, "Vamp à deux accords, alternance à la mesure : Im7, bIIImaj7 (la suite Im-bIII est la plus fréquente de WJazzD FUNK).",
         rep(8, ("I", "m7", 1), ("bIII", "maj7", 1))),
        ("vamp", 3, "Vamp à deux accords, alternance à la mesure : I9, IV9 (I7-IV7 et IV-I : suites de Chordonomicon et de LMD).",
         rep(8, ("I", "9", 1), ("IV", "9", 1))),
        ("vamp", 2, "Vamp à deux accords, deux mesures chacun : Im7, IV7.", rep(4, ("I", "m7", 2), ("IV", "7", 2))),
        ("vamp", 2, "Vamp à deux accords, alternance à la mesure : Im7, bVII7.", rep(8, ("I", "m7", 1), ("bVII", "7", 1))),
        ("vamp", 1, "Vamp à deux accords, deux mesures chacun : Im7, IVm7 (Im-IVm : WJazzD FUNK et Chordonomicon).", rep(4, ("I", "m7", 2), ("IV", "m7", 2))),
        ("vamp", 1, "Vamp à deux triades, alternance à la mesure : I, bVII (rock-funk mixolydien).", rep(8, ("I", "", 1), ("bVII", "", 1))),
        ("pont", 3, "Vamp de huit mesures (Im7, bVII7 à la mesure) puis pont : IVm7 (2), Im7 (2), bVImaj7, bVII7, V7 (2).",
         rep(4, ("I", "m7", 1), ("bVII", "7", 1)) + [("IV", "m7", 2), ("I", "m7", 2), ("bVI", "maj7", 1), ("bVII", "7", 1), ("V", "7", 2)]),
        ("pont", 3, "Im7 (4), IV7 (4), Im7 (4), puis IVm7 (2) et V7 (2) : le pont sur le IV, relance sur la dominante.",
         [("I", "m7", 4), ("IV", "7", 4), ("I", "m7", 4), ("IV", "m7", 2), ("V", "7", 2)]),
        ("pont", 2, "I9 (8), IV9 (4), I9 (3), V7 : verse sur un accord, pont sur le IV.",
         [("I", "9", 8), ("IV", "9", 4), ("I", "9", 3), ("V", "7", 1)]),
        ("mobile", 3, "Un accord par mesure : Im7, IVm7, Im7, bVII7 (trois accords sur huit mesures, pas de vamp).",
         rep(4, ("I", "m7", 1), ("IV", "m7", 1), ("I", "m7", 1), ("bVII", "7", 1))),
        ("mobile", 3, "Un accord par mesure : I9, IV9, I9, V7 (I-IV-I-V, la suite la plus fréquente de Chordonomicon FUNK).",
         rep(4, ("I", "9", 1), ("IV", "9", 1), ("I", "9", 1), ("V", "7", 1))),
        ("mobile", 2, "Un accord par mesure : Im7, bVImaj7, bVII7, Im7 (i-VI-VII).",
         rep(4, ("I", "m7", 1), ("bVI", "maj7", 1), ("bVII", "7", 1), ("I", "m7", 1))),
        ("mobile", 2, "Triades : I, IV, I, V à la mesure (accords majeurs sans septième : 47 % des accords de Chordonomicon FUNK).",
         rep(4, ("I", "", 1), ("IV", "", 1), ("I", "", 1), ("V", "", 1))),
        ("mobile", 2, "Triades : Im, bVII, bVI, bVII à la mesure (andalouse : bVI et bVII, 5 et 6 % des accords de Chordonomicon FUNK).",
         rep(4, ("I", "m", 1), ("bVII", "", 1), ("bVI", "", 1), ("bVII", "", 1))),
        ("mobile", 2, "Huit mesures répétées : Im7 (2), IVm7 (2), Im7 (2), bVII7, V7 à la blanche (changement au temps 3).",
         rep(2, ("I", "m7", 2), ("IV", "m7", 2), ("I", "m7", 2), ("bVII", "7", 1), ("V", "7", 0.5), ("bVII", "7", 0.5))),
    ],
    # groupe `grille` : nom, poids, étiquettes (étiquette, poids)
    "variants": [
        ("vamp", 3, [("vamp", 5), ("vamp_un", 1), ("pont", 1)]),
        ("pont", 3, [("pont", 4), ("vamp", 1)]),
        ("mobile", 4, [("mobile", 4), ("pont", 1)]),
    ],
}

# ── Blues : douze mesures, un créneau de trois pas (un quart de mesure) ───────────────────────────────────────────────
# Formes de WJazzD (formes_blues.json : changement rapide 73 %, ii-V aux mesures 9-10 56 %, retournement à la mesure 12 71 %, mineur 8 %) et de la
# théorie documentée (Open Music Theory, « Blues Harmony », CC BY-SA 4.0 : forme de base, changement rapide, retournement, blues mineur, blues de jazz).
BLUES = {
    "part": "Blues", "steps_per_bar": 12, "steps_per_chord": 3, "bars": 12,
    "loops": [
        ("basique", 4, "Forme de base : I7 (4), IV7 (2), I7 (2), V7, IV7, I7, V7 (la dernière mesure sur le V : retournement).",
         [("I", "7", 4), ("IV", "7", 2), ("I", "7", 2), ("V", "7", 1), ("IV", "7", 1), ("I", "7", 1), ("V", "7", 1)]),
        ("basique", 1, "Forme de base qui se pose : les mesures 11 et 12 restent sur I7 (fin de chanson, sans retournement).",
         [("I", "7", 4), ("IV", "7", 2), ("I", "7", 2), ("V", "7", 1), ("IV", "7", 1), ("I", "7", 2)]),
        ("changement_rapide", 4, "Changement rapide (quick change) : IV7 dès la mesure 2 ; V7 IV7 I7 V7 aux mesures 9 à 12.",
         [("I", "7", 1), ("IV", "7", 1), ("I", "7", 2), ("IV", "7", 2), ("I", "7", 2), ("V", "7", 1), ("IV", "7", 1), ("I", "7", 1), ("V", "7", 1)]),
        ("changement_rapide", 1, "Changement rapide qui se pose : mesures 11 et 12 sur I7.",
         [("I", "7", 1), ("IV", "7", 1), ("I", "7", 2), ("IV", "7", 2), ("I", "7", 2), ("V", "7", 1), ("IV", "7", 1), ("I", "7", 2)]),
        ("jazz", 3, "Blues à retournement I-VI-ii-V : VI7 à la mesure 8, IIm7, V7, I7, V7 aux mesures 9 à 12.",
         [("I", "7", 1), ("IV", "7", 1), ("I", "7", 2), ("IV", "7", 2), ("I", "7", 1), ("VI", "7", 1), ("II", "m7", 1), ("V", "7", 1), ("I", "7", 1), ("V", "7", 1)]),
        ("jazz", 4, "Blues de jazz : changement rapide, IIIm7-VI7 à la mesure 8, IIm7 V7 aux mesures 9 et 10, I7 puis IIm7-V7 à la mesure 12.",
         [("I", "7", 1), ("IV", "7", 1), ("I", "7", 2), ("IV", "7", 2), ("I", "7", 1), ("III", "m7", 0.5), ("VI", "7", 0.5), ("II", "m7", 1), ("V", "7", 1),
          ("I", "7", 1), ("II", "m7", 0.5), ("V", "7", 0.5)]),
        ("jazz", 3, "Blues de jazz sans mesure 8 mobile : changement rapide, I7 aux mesures 7 et 8, IIm7 V7 aux mesures 9 et 10, I7, V7.",
         [("I", "7", 1), ("IV", "7", 1), ("I", "7", 2), ("IV", "7", 2), ("I", "7", 2), ("II", "m7", 1), ("V", "7", 1), ("I", "7", 1), ("V", "7", 1)]),
        ("mineur", 4, "Blues mineur : Im7 (4), IVm7 (2), Im7 (2), bVI7, V7, Im7, V7.",
         [("I", "m7", 4), ("IV", "m7", 2), ("I", "m7", 2), ("bVI", "7", 1), ("V", "7", 1), ("I", "m7", 1), ("V", "7", 1)]),
        ("mineur", 3, "Blues mineur à ii-V : IIm7b5 puis V7 aux mesures 9 et 10, Im7, V7.",
         [("I", "m7", 4), ("IV", "m7", 2), ("I", "m7", 2), ("II", "m7b5", 1), ("V", "7", 1), ("I", "m7", 1), ("V", "7", 1)]),
        ("mineur", 2, "Blues mineur qui se pose : bVI7, V7, puis Im7 aux mesures 11 et 12.",
         [("I", "m7", 4), ("IV", "m7", 2), ("I", "m7", 2), ("bVI", "7", 1), ("V", "7", 1), ("I", "m7", 2)]),
        ("mineur", 1, "Blues mineur à changement rapide : IVm7 dès la mesure 2.",
         [("I", "m7", 1), ("IV", "m7", 1), ("I", "m7", 2), ("IV", "m7", 2), ("I", "m7", 2), ("bVI", "7", 1), ("V", "7", 1), ("I", "m7", 1), ("V", "7", 1)]),
    ],
    "variants": [
        ("classique", 5, [("basique", 1), ("changement_rapide", 1)]),
        ("jazz", 3, [("jazz", 1)]),
        ("mineur", 2, [("mineur", 1)]),
    ],
}


def steps_of(bars: float, spec: dict) -> int:
    steps = bars * spec["steps_per_bar"]
    if steps != int(steps) or int(steps) % spec["steps_per_chord"]:
        raise SystemExit(f"durée {bars} mesure(s) = {steps} pas : pas un multiple de {spec['steps_per_chord']}")
    return int(steps)


def loops_block(spec: dict) -> str:
    lines = [f"[harmony.parts.{spec['part']}]", 'kind = "chord_loop"', "loops = ["]
    for tag, weight, comment, chords in spec["loops"]:
        total = sum(steps_of(c[2], spec) for c in chords)
        if total != spec["bars"] * spec["steps_per_bar"]:
            raise SystemExit(f"{tag} : {comment} → {total} pas au lieu de {spec['bars'] * spec['steps_per_bar']}")
        lines.append(f"  # {comment}")
        lines.append(f'  {{ weight = {weight}, tag = "{tag}", chords = [')
        # Les répétitions identiques consécutives restent écrites : un accord par entrée, la boucle se lit comme la grille.
        for degree, quality, bars in chords:
            lines.append(f'    {{ semitones = {DEG[degree]}, quality = "{quality}", steps = {steps_of(bars, spec)} }},')
        lines.append("  ] },")
    lines.append("]")
    return "\n".join(lines)


def session_block(spec: dict) -> str:
    lines = [
        "# Groupe `grille` (021/G1, exposé à l'hôte) : il règle les étiquettes d'harmonie ; chaque chorus tire sa boucle parmi celles des étiquettes de la",
        "# variante (specs/021-sous-styles/g1-harmonie-funk-blues.md). Poids et formes : `construire.py` du même dossier ; sources : harmonium_lab",
        "# references/styles/harmonie/README.md § 6. La grille de l'hôte (training) reste prioritaire.",
        "",
    ]
    for name, weight, tags in spec["variants"]:
        lines += ["[[variants]]", 'group = "grille"', f'name = "{name}"', f'updated = "{UPDATED}"']
        if weight != 1:
            lines.append(f"weight = {weight}")
        lines.append("harmony = [" + ", ".join(f'{{ tag = "{t}", weight = {w} }}' for t, w in tags) + "]")
        lines.append("")
    return "\n".join(lines).rstrip()


def splice(path: Path, name: str, text: str, anchor: str | None = None, replace_until: str | None = None, at_end: bool = False) -> None:
    """Remplace le bloc `# g1:début <name>` … `# g1:fin <name>` ; au premier passage, le bloc prend la place de `anchor` jusqu'avant `replace_until`
    (expressions régulières multi-lignes), ou la fin du fichier."""
    start, end = f"# g1:début {name}", f"# g1:fin {name}"
    src = path.read_text(encoding="utf-8")
    block = f"{start}\n{text}\n{end}\n"
    if start in src:
        new = re.sub(re.escape(start) + r".*?" + re.escape(end) + r"\n", lambda _: block, src, count=1, flags=re.S)
    elif at_end:
        new = src.rstrip("\n") + "\n\n" + block
    else:
        m = re.search(anchor, src, flags=re.M)
        if not m:
            raise SystemExit(f"{path} : ancre introuvable ({anchor})")
        tail = re.search(replace_until, src[m.start():], flags=re.M)
        if not tail:
            raise SystemExit(f"{path} : fin de bloc introuvable ({replace_until})")
        new = src[: m.start()] + block + "\n" + src[m.start() + tail.start():]
    if new != src:
        path.write_text(new, encoding="utf-8")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--profiles", type=Path, default=Path(__file__).resolve().parents[3] / "profiles")
    args = ap.parse_args()
    for profile, spec in (("gmd_funk", FUNK), ("gmd_blues_shuffle", BLUES)):
        directory = args.profiles / profile
        splice(directory / "profile.toml", "harmonie", loops_block(spec), anchor=rf"^\[harmony\.parts\.{spec['part']}\]", replace_until=r"^\[accompaniment\]")
        session = directory / "session.toml"
        text = session.read_text(encoding="utf-8")
        if "exposed" not in text:
            marker = "# g1:début exposed"
            text = text.replace("\n[[variants]]", f'\n{marker}\nexposed = ["grille"]\n# g1:fin exposed\n\n[[variants]]', 1)
            session.write_text(text, encoding="utf-8")
        splice(session, "grille", session_block(spec), at_end=True)
        print(f"{profile} : {len(spec['loops'])} boucles, {len(spec['variants'])} variantes de grille")


if __name__ == "__main__":
    main()
