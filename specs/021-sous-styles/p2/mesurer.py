"""P2 : ce que jouent les percussions latines d'un dossier de MIDI (moteur ou références du labo), en chiffres.

Entrée : des fichiers `.mid` (le moteur : `harmonium-cli --export --record-midi` ; les références : MIDI que le juge L4 du labo
construit, mêmes programmes et contrôleurs que le moteur). Sortie : JSON et tableau Markdown.
  * par voix (note GM du canal 9) : coups par mesure, probabilité par pas (16 pas par mesure), vélocité moyenne, figure dominante
    et sa part des mesures non vides (« la figure est-elle tenue ? »), part de la voix dans les mesures ;
  * alignement : pour chaque mesure, côté de la clave (« trois » : pas 0, 6, 12 ; « deux » : 4, 8) et probabilité des voix latines
    sur chaque pas par côté ;
  * niveau (option `--rms`, `fluidsynth` en fichier seulement, jamais de son) : RMS (dBFS) de chaque couche seule (basse, accords,
    kit, percussions latines) et du mix, rendu comme le juge (16 kHz, SoundFont de GeneralUser GS, `-g 0.4`).
Dépendances : `mido`, `numpy`, `soundfile` (venv du labo).

    python3 mesurer.py --out /tmp/son.json --label son <dossier|fichier.mid> ...
"""

from __future__ import annotations

import argparse
import io
import json
import shutil
import subprocess
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import mido

ROLES = {
    36: "kick", 37: "sidestick", 38: "snare", 42: "hat_closed", 44: "hat_pedal", 46: "hat_open", 49: "crash", 43: "tom_low",
    50: "tom_high", 51: "ride", 53: "ride_bell", 56: "cowbell", 60: "bongo_hi", 61: "bongo_lo", 62: "conga_mute",
    63: "conga_open", 64: "conga_low", 65: "timbale_hi", 66: "timbale_low", 70: "maracas", 73: "guiro_short", 74: "guiro_long",
    75: "claves", 82: "shaker",
}
# Familles comparables à celles de la banque (G2G nomme conga, bongo, cowbell, guiro, timbale, clave, cabasa/maracas, shaker).
FAMILY = {"conga_mute": "conga", "conga_open": "conga", "conga_low": "conga", "bongo_hi": "bongo", "bongo_lo": "bongo",
          "timbale_hi": "timbale", "timbale_low": "timbale", "guiro_short": "guiro", "guiro_long": "guiro",
          "cowbell": "cloche", "ride_bell": "cloche_de_ride"}
KIT_NOTES = frozenset({35, 36, 37, 38, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 55, 57, 59})
CH_CHORDS, CH_BASS, CH_DRUMS = 1, 2, 9
LATIN_ROLES = ("claves", "conga", "cloche", "bongo", "guiro", "timbale", "maracas", "shaker")
CLAVE_THREE, CLAVE_TWO = (0, 6, 12), (4, 8)


def notes_of(midi: mido.MidiFile) -> list[tuple[int, int, int, int]]:
    """(tick absolu, canal, note, vélocité) des note_on non nuls, toutes pistes confondues."""
    out = []
    for track in midi.tracks:
        t = 0
        for m in track:
            t += m.time
            if m.type == "note_on" and m.velocity > 0:
                out.append((t, m.channel, m.note, m.velocity))
    return out


def layer_of(channel: int, note: int) -> str | None:
    if channel == CH_BASS:
        return "bass"
    if channel == CH_CHORDS:
        return "chords"
    if channel == CH_DRUMS:
        return "kit" if note in KIT_NOTES else "latin"
    return None


def solo(midi_bytes: bytes, keep: set[str] | None) -> bytes:
    """Le MIDI avec seulement les notes des couches de `keep` (None : tout)."""
    src = mido.MidiFile(file=io.BytesIO(midi_bytes))
    out = mido.MidiFile(type=src.type, ticks_per_beat=src.ticks_per_beat)
    for track in src.tracks:
        new, carry = mido.MidiTrack(), 0
        for m in track:
            if keep is not None and m.type in ("note_on", "note_off"):
                layer = layer_of(m.channel, m.note)
                if layer is not None and layer not in keep:
                    carry += m.time
                    continue
            new.append(m.copy(time=m.time + carry))
            carry = 0
        out.tracks.append(new)
    buf = io.BytesIO()
    out.save(file=buf)
    return buf.getvalue()


def render_rms_db(midi_bytes: bytes, soundfont: Path) -> float:
    import numpy as np
    import soundfile as sf

    exe = shutil.which("fluidsynth")
    with tempfile.TemporaryDirectory(prefix="p2-") as tmp:
        mid, wav = Path(tmp) / "in.mid", Path(tmp) / "out.wav"
        mid.write_bytes(midi_bytes)
        subprocess.run([exe, "-ni", "-g", "0.4", "-r", "16000", "-F", str(wav), str(soundfont), str(mid)], capture_output=True,
                       timeout=300, check=True)
        y, _ = sf.read(wav, dtype="float32")
    y = y.mean(axis=1) if y.ndim > 1 else y
    return float(20 * np.log10(np.sqrt(np.mean(np.square(y, dtype=np.float64))) + 1e-12))


def pattern_of(steps: set[int]) -> str:
    return "".join("x" if s in steps else "." for s in range(16))


def measure(files: list[Path], soundfont: Path | None) -> dict:
    hits = defaultdict(lambda: [0] * 16)  # (rôle) -> pas -> coups
    hits_by_side = defaultdict(lambda: {"three": [0] * 16, "two": [0] * 16})
    bars_side = Counter()
    velocities = defaultdict(list)
    bar_patterns = defaultdict(Counter)  # rôle -> motif d'une mesure -> mesures
    bars_total = 0
    bpms = []
    rms = defaultdict(list)
    for path in files:
        data = path.read_bytes()
        midi = mido.MidiFile(file=io.BytesIO(data))
        tpb = midi.ticks_per_beat
        for track in midi.tracks:
            tempos = [m.tempo for m in track if m.type == "set_tempo"]
            if tempos:
                bpms.append(mido.tempo2bpm(tempos[-1]))  # le dernier tempo écrit à t = 0 est celui que lit un lecteur
                break
        step_ticks = tpb / 4
        per_bar = defaultdict(lambda: defaultdict(set))  # mesure -> rôle -> pas
        notes = notes_of(midi)
        n_bars = max((t for t, *_ in notes), default=0) // (4 * tpb) + 1
        bars_total += n_bars
        for tick, ch, note, vel in notes:
            if ch != CH_DRUMS or note not in ROLES:
                continue
            role = FAMILY.get(ROLES[note], ROLES[note])
            bar, rest = divmod(tick, 4 * tpb)
            step = int(round(rest / step_ticks)) % 16
            if int(round(rest / step_ticks)) == 16:
                bar += 1
            hits[role][step] += 1
            velocities[role].append(vel)
            per_bar[bar][role].add(step)
        for bar, roles in per_bar.items():
            claves = roles.get("claves", set())
            side = "three" if claves & {0, 6, 12} and not claves & {4, 8} else "two" if claves & {4, 8} and not claves & {0, 6, 12} else None
            if side:
                bars_side[side] += 1
                for role, st in roles.items():
                    for s in st:
                        hits_by_side[role][side][s] += 1
            for role, st in roles.items():
                bar_patterns[role][pattern_of(st)] += 1
        if soundfont is not None:
            for name, keep in (("mix", None), ("bass", {"bass"}), ("chords", {"chords"}), ("kit", {"kit"}), ("latin", {"latin"})):
                rms[name].append(render_rms_db(solo(data, keep) if keep else data, soundfont))
    roles_out = {}
    for role, row in hits.items():
        patterns = bar_patterns[role]
        non_empty = sum(patterns.values())
        top, top_n = patterns.most_common(1)[0]
        roles_out[role] = {
            "hits_per_bar": round(sum(row) / bars_total, 2),
            "step_probability": [round(h / bars_total, 2) for h in row],
            "velocity_mean": round(sum(velocities[role]) / len(velocities[role]), 1),
            "top_pattern": top, "top_share": round(top_n / non_empty, 2), "bars_with_hits": round(non_empty / bars_total, 2),
        }
    sides = {}
    for role, by in hits_by_side.items():
        sides[role] = {s: [round(h / bars_side[s], 2) if bars_side[s] else None for h in by[s]] for s in ("three", "two")}
    out = {"files": len(files), "bars": bars_total, "bars_by_clave_side": dict(bars_side),
           "bpm": [round(min(bpms)), round(sorted(bpms)[len(bpms) // 2]), round(max(bpms))] if bpms else None,
           "roles": dict(sorted(roles_out.items())), "by_clave_side": sides}
    if rms:
        out["rms_db"] = {k: round(sum(v) / len(v), 2) for k, v in rms.items()}
        out["rms_db_relative_to_mix"] = {k: round(sum(v) / len(v) - sum(rms["mix"]) / len(rms["mix"]), 2) for k, v in rms.items()}
    return out


def table(label: str, res: dict) -> str:
    lines = [f"### {label} ({res['files']} fichiers, {res['bars']} mesures, tempo min/médiane/max {res['bpm']}, "
             f"côtés de clave {res['bars_by_clave_side']})", "",
             "| voix | coups/mesure | vélocité | pas 0 … 15 | figure dominante | part |", "|---|---:|---:|---|---|---:|"]
    for role, v in res["roles"].items():
        probs = " ".join("." if p == 0 else "1" if p >= 0.995 else f"{p:.2f}"[1:] for p in v["step_probability"])
        lines.append(f"| {role} | {v['hits_per_bar']} | {v['velocity_mean']} | {probs} | `{v['top_pattern']}` | {v['top_share']} |")
    if "rms_db" in res:
        lines += ["", "RMS de chaque couche seule (dBFS, rendu du juge) : " + ", ".join(f"{k} {v}" for k, v in res["rms_db"].items()),
                  "relatif au mix (dB) : " + ", ".join(f"{k} {v}" for k, v in res["rms_db_relative_to_mix"].items())]
    return "\n".join(lines)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="+", type=Path)
    ap.add_argument("--label", default="")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--soundfont", type=Path, help="GeneralUser-GS.sf2 : active la mesure de niveau (fluidsynth, fichiers seulement)")
    args = ap.parse_args()
    files = sorted(f for p in args.paths for f in ([p] if p.is_file() else p.glob("*.mid")))
    res = measure(files, args.soundfont)
    if args.out:
        args.out.write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
    print(table(args.label or "mesure", res))


if __name__ == "__main__":
    main()
