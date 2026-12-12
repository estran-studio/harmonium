#!/usr/bin/env python3
"""N1 (phase 021) : écrit `profiles/gmd_country/` à partir des mesures du labo.

Usage (venv du labo, qui lit le GMD en cache vérifié) :

    <labo>/.venv/bin/python specs/021-sous-styles/n1/generer.py --lab <labo> [--out profiles]

Entrées :
- `<labo>/references/styles/country-motifs.json` : motifs de basse, de comping et de batterie d'une mesure de 16 pas par
  sous-groupe de style Band-in-a-Box (`harmonium_lab.styles.country_build`, groupes `bluegrass`, `boom_chick`, `ballad`,
  `classic`, `contemporary`, feel droit) : part des mesures, degré, vélocité et durée de chaque pas ;
- `<labo>/references/styles/country_<groupe>_straight.json` : statistiques S1 du groupe (probabilités de la charleston
  ouverte par pas, tempos nominaux) ;
- le Groove MIDI Dataset v1.0.0, style `country` (2 fichiers `beat`, 27 `fill`) : le train beat (fichier à 114 BPM), le
  backbeat lent (fichier à 78 BPM), les relances et le micro-timing par voix.

Le script réécrit tous les fichiers du profil, README compris. Ce qui n'est PAS mesuré est écrit dans `RULES` et dit
tel quel dans le README et dans l'en-tête de chaque fichier : grilles par défaut, tonalités, instruments, arcs, mixage.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
B8 = ROOT / "specs/019-bibliotheque-accompagnements/b8"
sys.path.insert(0, str(B8))
sys.path.insert(0, str(ROOT / "specs/019-bibliotheque-accompagnements/r2-styles"))

import gmd_batterie as B  # noqa: E402
import habillage as H  # noqa: E402

ID = "gmd_country"
# Date de dernière modification des cinq sous-styles (`updated`, affichée par le studio) : R2 (11 déc.) a regénéré la batterie de tous.
# À mettre à jour quand un sous-style change (profiles/README.md, « Date d'une variante »).
UPDATED = "2026-12-11"
CHORD_TONES = ("root", "fifth")

# --------------------------------------------------------------------------------------------------------------------
# Sous-styles : nom de donnée, groupe du labo, poids de tirage, plage de tempo.
#
# Plage de tempo : centiles 10 et 90 des tempos NOMINAUX des styles Band-in-a-Box du groupe (`tempo_nominal` du JSON du
# labo), ramenés à la plage du profil. Poids : part des pièces du groupe dans la banque G2G droite (588 / 198 / 203 / 52 /
# 12 pièces), relevée pour que les petits groupes se tirent sur 16 graines (valeur de service).
SUBS: list[dict[str, Any]] = [
    {"name": "contemporary", "group": "contemporary:straight", "weight": 6, "bpm": (90.0, 140.0),
     "label": "country contemporain (« Country Contemporary » : country rock, Top 40, crossover)"},
    {"name": "two_step", "group": "classic:straight", "weight": 2, "bpm": (100.0, 165.0),
     "label": "country classique à deux temps (« Country Classic » droit : two-step, honky-tonk droit)"},
    {"name": "ballad", "group": "ballad:straight", "weight": 2, "bpm": (70.0, 120.0),
     "label": "ballade country (« Country Ballad » droite)"},
    {"name": "bluegrass", "group": "bluegrass:straight", "weight": 1, "bpm": (85.0, 165.0),
     "label": "bluegrass droit (batterie légère : caisse claire en 2 et 4 ou en contretemps)"},
    # P4 : le groupe est « train beat » (styles dont le nom long dit « train beat » : C_VINCE, C_VINCE2), non « boom chick » (genre de l'éditeur :
    # Chet Atkins, Judds, brushes contemporains : pas de caisse claire en doubles croches). Comping et batterie viennent du groupe train beat ;
    # la BASSE reste celle de `boom_chick` (`bass_group`) : calée sur le groupe train beat, elle s'éloigne de lui (0,67 → 0,76, durées et vélocités :
    # règle des 0,05 de la boucle d'évaluation). Plage de tempo : celle de l'ancien groupe, gardée (le groupe train beat nominal : 110 et 165 BPM ;
    # 165 sort du « 110-135 » de la table iReal et du fichier du GMD).
    {"name": "train_beat", "group": "train_beat:straight", "bass_group": "boom_chick:straight", "weight": 1, "bpm": (110.0, 135.0),
     "label": "train beat (styles « Train Beat » de la banque, GMD `country` 114 BPM)",
     # `ghost_density` 2 : la banque répète la MÊME mesure (couverture des motifs 0,98 ; retard 1 : 0,64) ; des coups fantômes tirés au sort au niveau 1
     # la détruiraient (0,14 ; 0,25) : ils ne viennent qu'au niveau 2, celui que le cadran de l'hôte demande pour les « notes fantômes ».
     "snare_keeper": True, "bank_velocity": True, "ghost_density": 2},
]
MIN_BPM, DEFAULT_BPM, MAX_BPM = 70.0, 115.0, 165.0

# Coups probabilistes de la batterie : fréquence par pas minimale (comme `gmd_batterie.PROB_FLOORS`) et niveau de rendu relatif d'un
# coup fantôme (règle de métier : la banque est séquencée, ses vélocités ne donnent pas de nuances).
GHOST_FLOOR = {1: 0.25, 2: 0.08}
GHOST_REL = {"kick": 0.75, "snare": 0.45, "sidestick": 0.7}

# Accents : l'écart de la vélocité de chaque pas à la moyenne de son motif est multiplié par ce facteur (règle de Q0 : écart-type
# par graine ≥ 12 pour les accords et ≥ 10 pour la basse ; la banque donne des moyennes par pas, dont l'écart-type est de 5 à 6, la
# dispersion mesurée venant des pièces entre elles). Le niveau moyen de chaque motif est conservé.
STRETCH = {"comp": 1.7, "bass": 1.9}


def stretch(values: list[int], k: float, lo: int, hi: int) -> list[int]:
    mean = sum(values) / len(values)
    return [max(lo, min(hi, round(mean + k * (v - mean)))) for v in values]


# Nombre de motifs gardés par sous-style et par couche, part minimale d'un motif.
TOP_BASS, TOP_COMP, TOP_DRUM = 10, 12, 6
MIN_SHARE = 0.008

# --- Règles de métier (non mesurées) --------------------------------------------------------------------------------
# Couplage au sous-style (`when`, 021/M1) : une variante absente de ce tableau reste tirable avec tous les sous-styles. Règles de
# métier (principe VII : aucune mesure ne dit quel kit va avec quelle ballade) pour éviter les mariages douteux : pas de kit power
# sur une ballade, balais seulement pour les sous-styles lents ou à deux temps, banjo dans les sous-styles à banjo, énergie haute
# interdite pour la ballade. Chaque groupe garde au moins une variante tirable par sous-style (vérifié au chargement du profil).
WHEN: dict[str, dict[str, list[str]]] = {
    "comping": {"banjo": ["two_step", "bluegrass", "train_beat"]},
    "kit": {"balais": ["two_step", "ballad"], "power": ["contemporary"]},
    "energie": {"fort": ["contemporary", "two_step", "bluegrass", "train_beat"]},
}


def when_line(group: str, name: str) -> list[str]:
    names = WHEN.get(group, {}).get(name)
    return [] if names is None else ["when = { sous_style = [" + ", ".join(f'"{n}"' for n in names) + "] }"]


KEYS = [("sol", 7, 3), ("do", 0, 3), ("re", 2, 3), ("la", 9, 3), ("mi", 4, 2), ("fa", 5, 1), ("sib", 10, 1)]
COMPING = [("acier", 25, 4), ("claire", 27, 3), ("piano", 0, 2), ("honky_tonk", 3, 1), ("banjo", 105, 1)]
BASSES = [("acoustique", 32, 3), ("doigts", 33, 3), ("mediator", 34, 2)]
KITS = [("standard", 0, 3), ("room", 8, 2), ("balais", 40, 2), ("power", 16, 1)]
# Étendue médiane d'un voicing mesurée : 4 à 8 demi-tons (G2G 5, LMD 8) : la triade serrée domine ; `open` (quatre sons) reste rare.
VOICINGS = [("triades_serrees", "close_triad", 5), ("triades_fixes", "fixed_triad", 2), ("ouvert", "open", 1)]
GRIDS = {
    "A": [
        (3, "0 5 0 7 0 5 7 0", "I IV I V I IV V I (couplet country à huit mesures)"),
        (2, "0 0 5 5 0 0 7 0", "I I IV IV I I V I"),
        (2, "0 9:m 5 7 0 9:m 5 7", "I vi IV V (deux fois, country contemporain)"),
        (1, "0 7 5 0 0 7 5 0", "I V IV I (deux fois, trois accords)"),
    ],
    "B": [
        (3, "5 5 0 0 7 7 0 0", "IV IV I I V V I I"),
        (2, "0 5 7 5 0 5 7 0", "I IV V IV I IV V I"),
        (2, "9:m 5 0 7 9:m 5 0 7", "vi IV I V (deux fois)"),
        (1, "0 4:m 5 7 0 4:m 5 7", "I iii IV V (deux fois)"),
    ],
}

TAGS = [s["name"] for s in SUBS]
GMD_SHARE = {"ballad": 0.2}


def pct(values: list[float], q: float) -> float:
    s = sorted(values)
    pos = (len(s) - 1) * q
    lo = int(pos)
    hi = min(lo + 1, len(s) - 1)
    return s[lo] + (s[hi] - s[lo]) * (pos - lo)


# --------------------------------------------------------------------------------------------------------------------
# Mesures du labo


def load_lab(lab: Path) -> dict[str, Any]:
    motifs = json.loads((lab / "references/styles/country-motifs.json").read_text())["groupes"]
    stats = {}
    for s in SUBS:
        stats[s["group"]] = json.loads((lab / f"references/styles/country_{s['group'].split(':')[0]}_straight.json").read_text())
    return {"motifs": motifs, "stats": stats}


def fifth_share(step: dict[str, Any]) -> float:
    return float(step["degrees"].get("fifth", 0.0))


def bass_templates(sub: dict[str, Any], motifs: dict[str, Any]) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    """Gabarits de basse d'un sous-style : un par motif mesuré, en deux variantes (fondamentale seule, alternance
    fondamentale-quinte) dont les poids suivent la part de quinte mesurée aux pas autres que le premier."""
    rows = [m for m in motifs[sub.get("bass_group", sub["group"])]["bass"] if m["share"] >= MIN_SHARE][:TOP_BASS]
    out, doc = [], []
    for m in rows:
        steps = sorted((int(s), v) for s, v in m["steps"].items())
        rhythm = []
        for i, (step, v) in enumerate(steps):
            gap = (steps[i + 1][0] if i + 1 < len(steps) else 16) - step
            dur = max(1, min(gap, round(v["dur_steps"] or 1)))
            rhythm.append({"step": step, "duration": dur, "velocity": round(v["vel"] or 80)})
        for h, v in zip(rhythm, stretch([h["velocity"] for h in rhythm], STRETCH["bass"], 40, 120)):
            h["velocity"] = v
        later = [fifth_share(v) for s, v in steps if s != 0]
        f = sum(later) / len(later) if later else 0.0
        weight = max(2, round(m["share"] * 100))
        alt = round(weight * min(1.0, 2 * f)) if len(steps) > 1 else 0
        doc.append({"pattern": m["pattern"], "share": m["share"], "fifth": round(f, 3), "weight": weight, "alt": alt})
        for variant, w in (("root", weight - alt), ("alt", alt)):
            if w <= 0:
                continue
            cycle = ["root"] * len(rhythm) if variant == "root" else [CHORD_TONES[i % 2] for i in range(len(rhythm))]
            out.append({"tag": sub["name"], "weight": w, "rhythm": rhythm, "cycle": cycle, "pattern": m["pattern"], "variant": variant})
    return out, doc


def comp_motifs(sub: dict[str, Any], motifs: dict[str, Any]) -> list[dict[str, Any]]:
    rows = [m for m in motifs[sub["group"]]["comp"] if m["share"] >= MIN_SHARE][:TOP_COMP]
    out = []
    for m in rows:
        hits = []
        for s, v in sorted(m["steps"].items(), key=lambda kv: int(kv[0])):
            step = int(s)
            hits.append({"step": step, "duration": max(1, round(v["dur_steps"] or 1)), "velocity": round(v["vel"] or 64)})
        for h, v in zip(hits, stretch([h["velocity"] for h in hits], STRETCH["comp"], 30, 110)):
            h["velocity"] = v
        for i, h in enumerate(hits):
            nxt = hits[i + 1]["step"] if i + 1 < len(hits) else 16
            h["duration"] = min(h["duration"], nxt - h["step"])
        out.append({"tag": sub["name"], "weight": max(2, round(m["share"] * 100)), "pattern": m["pattern"], "share": m["share"], "hits": hits})
    return out


def comp_phrases(motif_rows: list[dict[str, Any]], first: int) -> list[dict[str, Any]]:
    """Phrases de comping d'un sous-style (indices dans la liste de motifs du profil, `first` = indice du premier motif du
    sous-style) : groove tenu quatre mesures par motif, et alternance du motif le plus fréquent avec le suivant (règle de métier)."""
    out = []
    for i, m in enumerate(motif_rows):
        out.append({"tag": m["tag"], "weight": m["weight"], "motifs": [first + i] * 4, "at": "any"})
    if len(motif_rows) >= 2:
        a, b = first, first + 1
        out.append({"tag": motif_rows[0]["tag"], "weight": max(1, motif_rows[1]["weight"]), "motifs": [a, a, b, a], "at": "any"})
        out.append({"tag": motif_rows[0]["tag"], "weight": motif_rows[0]["weight"], "motifs": [a, b], "at": "part_end"})
    return out


# --------------------------------------------------------------------------------------------------------------------
# Batterie


def parse_drum_key(key: str) -> dict[str, list[int]]:
    out = {}
    for part in key.split("|"):
        out[part[0]] = [i for i, c in enumerate(part[1:]) if c == "x"]
    return out


def bank_drum_patterns(sub: dict[str, Any], motifs: dict[str, Any], stats: dict[str, Any]) -> list[dict[str, Any]]:
    """Patterns de batterie d'un sous-style depuis les mesures de la banque (une mesure = grosse caisse, caisse claire,
    charleston, ride) : trois niveaux de densité (0 timekeeper, 1 + grosse caisse et caisse claire, 2 + charleston ouverte
    à la fréquence mesurée par pas). Retourne des patterns au format de `gmd_batterie.build`."""
    group = sub["group"]
    rows = [m for m in motifs[group]["drums"] if m["share"] >= MIN_SHARE]
    if sub["name"] == "bluegrass":
        # Les 13 styles bluegrass ne partagent presque aucune mesure de batterie complète (les mesures d'un pattern de grosse caisse,
        # caisse claire et charleston ne dépassent pas 2,7 %) : les motifs sont ceux des couples grosse caisse / caisse claire de `S1`
        # (vus dans ≥ 2 pièces, part ≥ 3 %), sur une charleston en croches (figure de pulsation la plus fréquente du groupe : 37 %) ;
        # la mesure sans aucun coup du groupe (7 %) est gardée telle quelle.
        rows = []
        for ks in stats[group]["sources"]["groove2groove"]["drums"]["kick_snare_patterns"]:
            if ks["grid"].startswith("4/4 droit") and ks["share"] >= 0.03:
                kick, snare = ks["pattern"].split("/")
                rows.append({"pattern": f"K{kick}|S{snare}|H{'x.x.x.x.x.x.x.x.' if snare.strip('.') or kick.strip('.') else '.' * 16}|R{'.' * 16}",
                             "share": ks["share"], "vel": {"snare": 1.0}})
    by_step = stats[group]["sources"]["groove2groove"]["drums"]["step_probability_by_role"]["4/4 droit (16 pas)"]
    open_prob = by_step.get("hat_open", [0.0] * 16)
    patterns = []
    for m in rows:
        parts = parse_drum_key(m["pattern"])
        keeper_role, keeper = ("hat_closed", parts["H"]) if parts["H"] else (("ride", parts["R"]) if parts["R"] else (None, []))
        if sub.get("snare_keeper") and parts["S"]:
            # Train beat : la caisse claire en croches ou en doubles croches EST la pulsation (comme dans le fichier du GMD) ; la
            # charleston (1 et 3) et le ride, quand le motif en a, passent au niveau 1 avec la grosse caisse.
            keeper_role, keeper = "snare", parts["S"]
        if keeper_role is None and not (parts["K"] or parts["S"]):
            # La mesure sans aucun coup (mesurée dans le groupe) : un silence à chaque niveau.
            for density in (0, 1, 2):
                patterns.append({"density": density, "weight": max(1, round(m["share"] * 1000)), "tag": sub["name"], "hits": [],
                                 "sources": [f"{group} : mesure sans coup"], "bank": True})
            continue
        if sum(len(v) for v in parts.values()) < 4:
            continue  # mesure presque vide (moins de quatre attaques tous rôles confondus) : pas un pattern de batterie
        if keeper_role is None:
            continue  # pas de timekeeper : le pattern ne se compose pas sur trois niveaux (écarté, dit dans le README)
        vel = m["vel"]
        snare_role = "sidestick" if "sidestick" in vel and "snare" not in vel else "snare"
        weight = max(1, round(m["share"] * 1000))
        sources = [f"{group} : {m['pattern']}"]
        group_vel = stats[group]["sources"]["groove2groove"]["drums"].get("velocity_by_role", {})

        def rel(role: str) -> float:
            """Vélocité relative au niveau de rendu de la voix : 1,0 (vélocité de la voix) sauf pour un sous-style qui garde le niveau
            mesuré de son groupe (`bank_velocity` : moyenne du rôle dans ce motif, à défaut dans le groupe ; plafonnée à 1,3)."""
            if not sub.get("bank_velocity"):
                return 1.0
            v = vel.get(role) or (group_vel.get(role) or {}).get("mean")
            return min(1.3, v / B.RENDER_LEVEL[role]) if v else 1.0

        for density in (0, 1, 2):
            hits = [{"step": s, "role": keeper_role, "note": {"hat_closed": 42, "snare": 38}.get(keeper_role, 51), "rel": rel(keeper_role)} for s in keeper]
            if density >= 1:
                hits += [{"step": s, "role": "kick", "note": 36, "rel": rel("kick")} for s in parts["K"]]
                if keeper_role != snare_role:
                    hits += [{"step": s, "role": snare_role, "note": 37 if snare_role == "sidestick" else 38, "rel": rel(snare_role)} for s in parts["S"]]
                if sub.get("snare_keeper"):
                    hits += [{"step": s, "role": "hat_closed", "note": 42, "rel": rel("hat_closed")} for s in parts["H"]]
                    hits += [{"step": s, "role": "ride", "note": 51, "rel": rel("ride")} for s in parts["R"]]
            if density >= sub.get("ghost_density", 1):
                # Coups probabilistes (A6) : un pas absent du pattern où la grosse caisse, la caisse claire ou le cross-stick du groupe joue
                # avec une fréquence mesurée (par pas, sur toutes les mesures du groupe) d'au moins `GHOST_FLOOR[density]`.
                taken = {(h["step"], h["role"]) for h in hits}
                for role, voice_note in (("kick", 36), ("snare", 38), ("sidestick", 37)):
                    for step, p in enumerate(by_step.get(role, [])):
                        if p >= GHOST_FLOOR[density] and (step, role) not in taken and not (role == "kick" and step in parts["K"]) \
                                and not (role in ("snare", "sidestick") and step in parts["S"]):
                            hits.append({"step": step, "role": role, "note": voice_note,
                                         "rel": rel(role) if sub.get("bank_velocity") else GHOST_REL[role], "p": round(float(p), 2)})
            if density == 2 and keeper_role == "hat_closed":
                for s, p in enumerate(open_prob):
                    if p >= 0.06 and s not in parts["K"] and s % 2 == 0:
                        # coup probabilistique à la fréquence mesurée du groupe : la charleston ouverte remplace la fermée
                        hits = [h for h in hits if not (h["step"] == s and h["role"] == "hat_closed")]
                        hits.append({"step": s, "role": "hat_open", "note": 46, "rel": 1.0, "p": round(float(p), 2)})
                        hits.append({"step": s, "role": "hat_closed", "note": 42, "rel": 1.0, "p": round(1 - float(p), 2)})
            hits.sort(key=lambda h: (h["step"], B.VOICES[h["role"]][1] != "PercussionLow", h["role"]))
            patterns.append({"density": density, "weight": weight, "tag": sub["name"], "hits": hits, "sources": sources, "bank": True})
    return patterns


def gmd_file_patterns(measures: list[Any], tag: str, keeper: str, source: str, weight: int, G: Any) -> list[dict[str, Any]]:
    """Patterns d'un fichier GMD, par seuils de probabilité par pas (comme `gmd_batterie.build`)."""
    medians = G.role_velocity_medians(measures)
    n = len(measures)
    thresholds = {
        0: {keeper: 0.5},
        1: {keeper: 0.5, "kick": 0.5, "snare": 0.5, "sidestick": 0.5, "hat_pedal": 0.5, "hat_closed": 0.5, "hat_open": 0.5},
        2: {keeper: 0.5, "kick": 0.5, "snare": 0.5, "sidestick": 0.5, "hat_pedal": 0.5, "hat_closed": 0.5, "hat_open": 0.5, "crash": 0.5},
    }
    floors = {1: {"kick": 0.25, "snare": 0.25}, 2: {"kick": 0.08, "snare": 0.08, "hat_open": 0.20}}
    out = []
    for density, thr in thresholds.items():
        hits = []
        for role, t in thr.items():
            floor = floors.get(density, {}).get(role, t)
            for step in range(16):
                present = [m.steps[role][step] for m in measures if step in m.steps.get(role, {})]
                frac = len(present) / n
                if frac >= min(t, floor) and present:
                    rel = sum(v / medians[role] for v, _, _ in present) / len(present)
                    note = sorted(Counter(nn for _, nn, _ in present).items(), key=lambda kv: (-kv[1], kv[0]))[0][0]
                    hit = {"step": step, "role": role, "note": note, "rel": rel}
                    if frac < t:
                        hit["p"] = round(frac, 2)
                    hits.append(hit)
        hits.sort(key=lambda h: (h["step"], B.VOICES[h["role"]][1] != "PercussionLow", h["role"]))
        out.append({"density": density, "weight": weight, "tag": tag, "hits": hits, "sources": [source], "bank": False})
    return out


def drum_data(lab: Path, motifs: dict[str, Any], stats: dict[str, Any]) -> dict[str, Any]:
    results = B.load_results(lab)
    sys.path.insert(0, str(lab / "src"))
    from harmonium_lab.backing import gmd_styles as G  # noqa: PLC0415

    beats = {r.row.bpm: r for r in results if r.row.style == "country" and r.row.beat_type == "beat" and r.feel == "straight" and r.measures}
    slow = beats[78]
    # Relances : fichiers `fill` du GMD country (seuil de L2 relâché de 3 à 2 fichiers : trois groupes seulement).
    spec = B.DrumSpec(["country"], min_files=1, min_measures=4, max_share=1.0, max_groups=7, min_fill_files=2, arc_tags=["hat"])
    base = B.build(results, spec, lab)

    patterns: list[dict[str, Any]] = []
    # GMD : backbeat lent (charleston sur les contretemps) pour `ballad`. Le train beat du GMD (fichier à 114 BPM) n'entre plus dans
    # `train_beat` depuis P4 : sa caisse claire est à 96 contre 44,5 dans la banque (aux balais) ; sa grosse caisse, elle, n'était pas fausse :
    # la banque la joue aussi (2,87 coups par mesure ; 021/R2, la première mesure ne lisait pas la grosse caisse GM 35), et les patterns de la
    # banque la portent (README du profil).
    patterns += gmd_file_patterns(slow.measures, "ballad", "hat_closed", "GMD country, fichier à 78 BPM (backbeat lent, 47 mesures)", 4, G)
    for s in SUBS:
        patterns += bank_drum_patterns(s, motifs, stats)
    # Poids des patterns du GMD : une part fixe du poids de leur étiquette (valeur de service ; les poids de la banque sont des
    # parts de mesures, ceux du GMD des effectifs de deux fichiers, non comparables) : `ballad` 20 %.
    for tag, frac in GMD_SHARE.items():
        for density in (0, 1, 2):
            bank = sum(p["weight"] for p in patterns if p["tag"] == tag and p["bank"] and p["density"] == density)
            for p in patterns:
                if p["tag"] == tag and not p["bank"] and p["density"] == density:
                    p["weight"] = max(1, round(bank * frac / (1 - frac)))

    # Phrases : groove tenu 4 mesures par pattern, et alternance des deux premiers patterns d'une étiquette.
    phrases = []
    for tag in TAGS:
        for density in (0, 1, 2):
            idx = [i for i, p in enumerate(patterns) if p["tag"] == tag and p["density"] == density]
            for i in idx:
                phrases.append({"density": density, "weight": patterns[i]["weight"], "tag": tag, "bars": 4, "patterns": [i] * 4})
            if len(idx) >= 2:
                phrases.append({"density": density, "weight": max(1, patterns[idx[1]]["weight"]), "tag": tag, "bars": 4,
                                "patterns": [idx[0], idx[0], idx[1], idx[0]]})
    used = {h["role"] for p in patterns for h in p["hits"]}
    used |= {h["role"] for f in base["fills"] for bar in f["bars"] for h in bar}
    voices = {}
    for role in sorted(used, key=lambda r: (B.VOICES[r][1] != "PercussionLow", B.VOICES[r][0])):
        name, track = B.VOICES[role]
        voices[role] = {"name": name, "note": {"kick": 36, "snare": 38, "sidestick": 37, "hat_closed": 42, "hat_pedal": 44, "hat_open": 46,
                                               "ride": 51, "crash": 49, "tom_high": 50, "tom_mid": 47, "tom_low": 43, "ride_bell": 53}[role],
                        "track": track, "velocity": B.RENDER_LEVEL[role]}
    return {"voices": voices, "patterns": patterns, "phrases": phrases, "fills": base["fills"], "fill_tags": [t for t in TAGS if t != "bluegrass"], "stats": base["stats"],
            "slow": slow.row.path}


# --------------------------------------------------------------------------------------------------------------------
# Écriture des fichiers


def t(**kw: Any) -> str:
    return "{ " + ", ".join(f"{k} = {v}" for k, v in kw.items()) + " }"


def q(s: str) -> str:
    return '"' + s + '"'


def chord_line(spec: str) -> list[str]:
    out = []
    for tok in spec.split():
        semis, _, quality = tok.partition(":")
        out.append(f'    {{ semitones = {semis}, quality = "{quality}", steps = 16 }},')
    return out


def profile_toml(ctx: dict[str, Any]) -> str:
    bpm_lo, bpm_mid, bpm_hi = MIN_BPM, DEFAULT_BPM, MAX_BPM
    out: list[str] = []
    out.append(f"""# Profil `{ID}` (phase 021, N1) : accompagnement country sous une grille.
#
# Le nom est celui de la source qui définit le style (principe VII) : la batterie vient du style `country` du Groove MIDI
# Dataset v1.0.0 (2 fichiers `beat`, 2 batteurs, « trop peu » ; 27 relances). La basse, le comping et les patterns de batterie
# des sous-styles sont MESURÉS dans la banque de référence du labo (`country_bluegrass`, phase 021 L2 : styles Band-in-a-Box
# de Groove2Groove, étiquette fine du genre, tempo et feel de l'éditeur) : probabilités par pas, degrés, vélocités, durées. Ce qui n'est
# mesuré nulle part est DIT ICI et dans le README : grilles par défaut, tonalités, instruments, kits, voicings, arcs, mixage.
# `specs/021-sous-styles/n1/generer.py` écrit ces fichiers à partir des JSON du labo et du GMD.
#
# Ce profil joue sous une grille fournie par l'utilisateur (accords relatifs à la tonique, aucune mélodie). Feel droit : les
# feels ternaires du country (honky-tonk, two-beat swing, 12/8 : 24 % de la banque Band-in-a-Box) changent le nombre de pas par
# mesure et relèvent d'un autre profil (décision D1 de la phase 021).
#
# Sous-styles (groupe de session `sous_style`, exposé à l'hôte par `exposed` ; les groupes `comping`, `kit` et `energie` en
# dépendent par `when`) : `contemporary`, `two_step`, `ballad`, `bluegrass`, `train_beat`. Chacun règle le tempo et les étiquettes (`tag`)
# de la basse, du comping et de la batterie : les gabarits, rythmes et patterns de chaque étiquette sont ceux de son groupe.""")
    out.append("")
    out += ["[files]", 'cells = "cells.toml"', 'percussion = "percussion.toml"', 'arrangement = "arrangement.toml"',
            'dynamics = "dynamics.toml"', 'set = "set.toml"', 'arc = "arc.toml"', 'session = "session.toml"', ""]
    out += ["[meta]", f'id = "{ID}"', 'name = "Accompagnement country (GMD country, banque Band-in-a-Box)"',
            'tradition = "Country nord-américain, 4/4 droit : batterie du Groove MIDI Dataset v1.0.0 (style country, 2 fichiers, 2 batteurs) ; basse, comping et patterns de batterie par sous-style mesurés sur 253 styles Band-in-a-Box (Groove2Groove, 1 407 pièces de basse) ; grilles, instruments et arcs : règles de métier"',
            'tags = ["country", "accompagnement", "grille"]', 'aliases = ["country"]']
    out.append('corpus = """\\')
    out.append(ctx["corpus"] + '"""')
    out.append("")
    out += ["[meter]", "time_signature = { numerator = 4, denominator = 4 }", "steps_per_bar = 16", "steps_per_unit = 2",
            "steps_per_pulse = 4", "pulses_per_bar = 4",
            "# Feel droit : rapport de swing 0,5 (les 2 fichiers `beat` du GMD country sont droits ; la banque droite est celle du profil).",
            "default_swing_ratio = 0.5",
            f"# Tempo : centiles 10 et 90 des tempos de la banque, tous groupes droits (G2G nominal 75 à 150 ; LMD 73 à 145), élargis aux plages",
            f"# des sous-styles (`session.toml` : ballade 70, bluegrass 165) ; défaut = médiane G2G 115 (LMD : 106 ; GMD : 78 et 114).",
            f"default_bpm = {bpm_mid}", f"min_bpm = {bpm_lo}", f"max_bpm = {bpm_hi}", ""]
    out += ["[form]", "sequence = [0, 1]"]
    for name in ("A", "B"):
        out += ["[[form.parts]]", f'name = "{name}"', "melody_center_offset = 0", "phrase_ends = [8]",
                'roles = ["Open", "Free", "Free", "Free", "Free", "Free", "Free", "Free"]', ""]
    keys = ", ".join(f"{{ key = {k}, mode = \"ionian\", weight = {w} }}" for _, k, w in KEYS)
    out += ["# Pas de mélodie jouée : mêmes réglages neutres que `gmd_pop`.", "[melody]", "cell_units = 8",
            "strong_units = [0, 2, 4, 6]", "weak_units = [1, 3, 5, 7]", f"key_modes = [{keys}]", "[melody.params]",
            "weight_role_run = 3", "weight_role_arp = 0", "weight_role_turn = 0", "max_continuity_step_distance = 2",
            "continuity_max_retries = 8", "melody_center_midi = 72", "tonic_midi_min = 60", "tonic_midi_max = 72",
            "tessitura_min = 55", "tessitura_max = 88", "base_velocity = 80", "strong_eighth_velocity_offset = 8",
            "even_eighth_velocity_offset = -6", ""]
    out += ["[harmony]", 'model = "loop"', "steps_per_chord = 4",
            "# Un tirage de grille par chorus (A7) : le chorus n joue le tirage n mod 4 (le premier est celui de l'air).",
            "tour_variants = 4", ""]
    names = {"A": "Couplet (huit mesures) : quatre grilles de forme commune (règles de métier : progressions de trois et quatre accords, relatives à la tonique).",
             "B": "Refrain (huit mesures) : quatre grilles."}
    for part in ("A", "B"):
        out += [f"# {names[part]}", f"[harmony.parts.{part}]", 'kind = "chord_loop"', "loops = ["]
        for w, spec, comment in GRIDS[part]:
            out.append(f"  # {comment}")
            out.append(f"  {{ weight = {w}, chords = [")
            out += chord_line(spec)
            out.append("  ] },")
        out += ["]", ""]
    out += ["[accompaniment]", "strong_steps = [0, 8]", "strong_weight = 2", "weak_weight = 1", 'tie_priority = ["I", "V", "IV"]', ""]
    out += ["# Basse : un gabarit par motif mesuré de chaque sous-style (rythme : pas, durée et vélocité moyens du motif dans la banque),",
            "# en deux variantes : fondamentale seule, et alternance fondamentale-quinte (`cycle`), dont les poids suivent la part de quinte",
            "# mesurée aux pas autres que le premier (voir README, table « Basse »). Les étiquettes (`tag`) sont celles des sous-styles :",
            "# la variante de session les nomme (`session.toml`). Fenêtre 29..43 (registre mesuré : médiane 34 à 36, p5 28-29, p95 41-43).",
            "[accompaniment.bass]", "low = 29", "high = 43", "motifs = []", ""]
    for tpl in ctx["bass"]:
        out.append(f"# {tpl['tag']} : {tpl['pattern']} ({tpl['variant']})")
        out.append("[[accompaniment.bass.templates]]")
        out.append(f"weight = {tpl['weight']}")
        out.append(f'tag = "{tpl["tag"]}"')
        out.append("bars = 1")
        out.append("rhythm = [" + ", ".join(t(step=h["step"], duration=h["duration"], velocity=h["velocity"]) for h in tpl["rhythm"]) + "]")
        out.append("cycle = [" + ", ".join("{ degree = " + q(d) + " }" for d in tpl["cycle"]) + "]")
        out.append("")
    out += ["# Comping : un motif par rythme mesuré de chaque sous-style (pas joués, durée médiane en pas et vélocité moyenne par pas).",
            "[accompaniment.chords]", "center = 62", "max_drift = 6", "default_pattern = 0", 'voicing = "close_triad"',
            "color = { none_weight = 6, published_weight = 1 }", "register_drift = { step = 2, max = 4 }", "low = 52", "high = 76",
            "patterns = [{ hits = [{ step = 0, duration = 8, velocity = 80 }, { step = 8, duration = 8, velocity = 70 }] }]", "comping = ["]
    for i, c in enumerate(ctx["comp"]):
        hits = ", ".join(t(step=h["step"], duration=h["duration"], velocity=h["velocity"]) for h in c["hits"])
        out.append(f"  # {i} {c['tag']} : {c['pattern']}")
        out.append(f'  {{ weight = {c["weight"]}, tag = "{c["tag"]}", hits = [{hits}] }},')
    out.append("]")
    out += ["", STRUM]
    for ph in ctx["comp_phrases"]:
        out += ["", "[[accompaniment.chords.phrases]]", f"weight = {ph['weight']}", f'tag = "{ph["tag"]}"']
        if ph["at"] != "any":
            out.append(f'at = "{ph["at"]}"')
        out.append(f"motifs = {ph['motifs']}")
    out += ["", "[instruments]", "melody_program = 0", "chords_program = 25", "bass_program = 33", "percussion_bank = 128",
            "percussion_program = 0", "", "[ornaments]", "rate_scale = 0.0", ""]
    out.append(ctx["performance"])
    out.append(MIX)
    return "\n".join(_squash(out)).rstrip("\n") + "\n"


STRUM = """\
# Égrenage (strum) de la guitare, ancré sur la première corde (Q0, `anchor = 0`) ; valeurs de service (la banque, séquencée, n'en mesure aucune).
[accompaniment.chords.spread]
down_gap_ms = 7.0
up_gap_ms = 5.0
up_note_count = 3
gap_jitter = 0.3
anchor = 0.0
tempo_exponent = 0.0
ref_bpm = 120.0
max_spread_ratio = 0.4
velocity_slope = 4
velocity_jitter = 4"""

MIX = """\
# Mixage : niveaux de `gmd_pop` (calés hors ligne sur −26 / −25 / −25,5 LUFS par piste en solo) ; aucun recalage propre au
# country (guitare acoustique à la place du piano) : réglage de service, à écouter.
[mix]
master_db = 20.0
[mix.room]
room_size = 0.3
damping = 0.6
width = 0.6
level = 0.15
[mix.tracks.Melody]
level_db = 0.0
pan = 0.0
reverb_send = 0.0
[mix.tracks.Chords]
level_db = -13.6
pan = -0.25
reverb_send = 0.15
[mix.tracks.Bass]
level_db = -14.4
pan = 0.0
reverb_send = 0.05
[mix.tracks.PercussionLow]
level_db = -12.6
pan = 0.0
reverb_send = 0.1
[mix.tracks.PercussionHigh]
level_db = -12.6
pan = 0.1
reverb_send = 0.1
[mix.eq]
highpass_hz = 35.0
presence_hz = 3000.0
presence_db = 1.0
presence_q = 0.8"""


def _squash(lines: list[str]) -> list[str]:
    out: list[str] = []
    for line in lines:
        if line == "" and out and out[-1] == "":
            continue
        out.append(line)
    return out


def performance_toml(timing: dict[int, dict[str, float]], notes: set[int]) -> str:
    """Micro-timing (A6) : voix de la batterie (médianes du GMD country, en fraction de pas au tempo par défaut) et, comme Q0, basse sur
    la grosse caisse et accords sur la moyenne caisse claire / charleston, pas par pas."""
    # Q0 : `jitter` de la batterie = √3 × écart-type INTRA-fichier du GMD (0,03 à 0,05 pas : 0,06 au plus) ; l'écart mesuré sur les deux fichiers
    # mêle deux batteurs (0,1, plafond d'A6) et n'est pas la dispersion d'un batteur.
    timing = {note: {**t, "jitter": min(t.get("jitter", 0.06), 0.06)} for note, t in timing.items()}
    voices = H.voices_toml(timing, notes, True)
    kick = timing.get(36, {"on_beat": 0.0, "off_beat": 0.0})
    snare = timing.get(38, {"on_beat": 0.0, "off_beat": 0.0})
    hat = timing.get(42, snare)

    def offs(source: list[dict[str, float]]) -> list[float]:
        out = []
        for step in range(16):
            place = "on_beat" if step % 4 == 0 else "off_beat"
            out.append(round(sum(s.get(place, s["on_beat"]) for s in source) / len(source), 4))
        return out

    return "\n".join([
        "# Mise en place (A6, Q0) : décalages par voix de la batterie = médianes du GMD country (ms au tempo par défaut) ; basse sur la",
        "# grosse caisse, accords sur la moyenne caisse claire et charleston, pas par pas ; `jitter` des voix 0,06 pas au plus (Q0, intra-fichier)",
        "# ; basse et accords 0,02 pas ; vélocités bornées à 32..118 comme Q0.",
        voices,
        "[performance.tracks.Bass]", f"offsets = {offs([kick])}", "jitter = 0.02", "velocity_min = 32", "velocity_max = 118",
        "[performance.tracks.Chords]", f"offsets = {offs([snare, hat])}", "jitter = 0.02", "velocity_min = 32", "velocity_max = 118", ""])


def dynamics_toml(pop: str) -> str:
    text = pop
    text = re.sub(r"^# Pilotage.*?\n(?=neutral_valence)", (
        "# Pilotage par les quatre émotions : réglages de service (copie de `gmd_pop`, tempo adapté), aucune mesure de corpus ne relie une\n"
        "# émotion à un paramètre. Arousal : tempo (−15 à +15 BPM autour du tempo de la variante de session), vélocités des trois pistes,\n"
        "# niveau de densité de la batterie (0 : timekeeper seul ; 1 : ossature ; 2 : notes fantômes). Tonalité : tirée par la variante\n"
        "# de session (`session.toml`) ; les seuils de bascule parallèle sont écartés de la valence neutre (0,3).\n"), text, flags=re.S | re.M)
    text = re.sub(r"^tempo_offset = .*$", "tempo_offset = [[0.0, -15.0], [0.5, 0.0], [1.0, 15.0]]", text, flags=re.M)
    colors = ", ".join(f'{{ key = {k}, mode = "ionian", weight = [[0.0, 1.0], [1.0, 1.0]] }}' for _, k, _ in KEYS)
    text = re.sub(r"^color = .*$", f"color = [{colors}]", text, flags=re.M)
    return text


def arc_toml() -> str:
    return """\
# Arc de gmd_country sur plusieurs chorus (A3) : valeurs de service, aucune mesure de corpus (la banque donne des motifs d'une
# mesure, pas la forme d'un morceau). L'arc ne nomme NI étiquette de comping, NI de batterie, NI de basse : la variante de session
# `sous_style` les règle pour toute la session (une étiquette d'arc passerait devant). Il règle l'intensité, la densité, les breaks
# et la retombée. Il ne fixe PAS `percussion_density` : une variante d'arc qui le fixe remplace le niveau de batterie demandé par
# l'hôte (`SetPercussionDensity`), le cadran Batterie n'aurait plus d'effet ; le niveau vient donc de l'hôte, modulé par
# `intensity` et `density`.
#   1      exposition : doux ;
#   2-3    corps : intensité du profil ; une variante plus forte (break d'une mesure avant le chorus suivant) ;
#   4      retombée (`fall`, nombre de chorus connu) : doux, stop-time sur les deux dernières mesures ;
# au-delà : le sommet (plus fort), puis le corps et le sommet en boucle.
repeat_from = 1

[[stages]]
choruses = 1
variants = [
  { weight = 3, intensity = 0.7, density = 0.9 },
  { weight = 1, intensity = 0.8, density = 1.0 },
]

[[stages]]
choruses = 2
variants = [
  { weight = 2, intensity = 1.0 },
  { weight = 1, intensity = 1.15, density = 1.1, breaks = [{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }] },
]

[[stages]]
choruses = 1
variants = [
  { intensity = 1.3, density = 1.3, breaks = [{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }] },
]

[[fall]]
intensity = 0.5
density = 0.5
breaks = [{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }]
"""


def session_toml(ctx: dict[str, Any]) -> str:
    n_dress = 1
    groups = [len(SUBS), len(KEYS), len(COMPING), len(BASSES), len(KITS), len(VOICINGS), 2, 3, 4]
    for g in groups:
        n_dress *= g
    out = [f"""# Habillage par graine de `{ID}` (A2) : un tirage par groupe, les groupes se combinent (au plus {n_dress} habillages, moins avec les `when`). GÉNÉRÉ par
# `specs/021-sous-styles/n1/generer.py`.
#
# Groupe `sous_style`, exposé à l'hôte (`exposed`) : tempo (centiles 10 et 90 des tempos nominaux des styles Band-in-a-Box du
# groupe) et étiquettes de basse, de comping et de batterie. Les groupes `comping` (banjo), `kit` (balais, power) et `energie`
# (fort) dépendent du sous-style par `when` (règles de métier, `WHEN` du générateur) : pas de kit power sur une ballade, pas
# d'énergie haute en ballade, balais seulement en ballade et two-step, banjo seulement aux sous-styles qui le portent. Une variante
# imposée par l'hôte l'emporte même hors de sa condition. Le tempo n'est pas un groupe : il est porté par `sous_style`.
#
# Mesuré : les plages de tempo, les poids de `sous_style` (parts de pièces de la banque, relevées pour les petits groupes).
# Règles de métier : tonalités courantes du country à la guitare, programmes (GeneralUser GS, banque 0, tous vérifiés dans le `phdr` :
# 25 acier, 27 claire, 0 piano, 3 honky-tonk, 105 banjo ; basses 32, 33, 34 ; kits 0 standard, 8 room, 40 balais, 16 power),
# kits, voicings, registre, énergie, arcs. Aucune zone Odin. Le tempo de l'hôte (`SetBpm`), son swing et son `[fixed_tonality]`
# gagnent sur la variante.

exposed = ["sous_style"]
"""]
    for s in SUBS:
        out += ["[[variants]]", 'group = "sous_style"', f'name = "{s["name"]}"', f'updated = "{UPDATED}"', f"weight = {s['weight']}", f"bpm = [{s['bpm'][0]}, {s['bpm'][1]}]",
                f"comping = [{{ tag = \"{s['name']}\" }}]", f"percussion = [{{ tag = \"{s['name']}\" }}]", f"bass = [{{ tag = \"{s['name']}\" }}]", ""]
    for name, key, w in KEYS:
        out += ["[[variants]]", 'group = "tonalite"', f'name = "{name}_ionian"', f"weight = {w}", f'tonality = {{ key = {key}, mode = "ionian" }}', ""]
    for name, prog, w in COMPING:
        out += ["[[variants]]", 'group = "comping"', f'name = "{name}"', f"weight = {w}", *when_line("comping", name), f"instruments = {{ chords_program = {prog} }}", ""]
    for name, prog, w in BASSES:
        out += ["[[variants]]", 'group = "basse"', f'name = "{name}"', f"weight = {w}", f"instruments = {{ bass_program = {prog} }}", ""]
    for name, prog, w in KITS:
        out += ["[[variants]]", 'group = "kit"', f'name = "{name}"', f"weight = {w}", *when_line("kit", name), f"instruments = {{ percussion_bank = 128, percussion_program = {prog} }}", ""]
    for name, voicing, w in VOICINGS:
        out += ["[[variants]]", 'group = "voicing"', f'name = "{name}"', f"weight = {w}", f'voicing = "{voicing}"', ""]
    out += ["[[variants]]", 'group = "registre"', 'name = "normal"', "weight = 4", "",
            "[[variants]]", 'group = "registre"', 'name = "haut"', "register_octaves = { Chords = 1 }", "",
            "[[variants]]", 'group = "energie"', 'name = "doux"', "intensity = 0.85", "density = 0.85", "",
            "[[variants]]", 'group = "energie"', 'name = "normal"', "weight = 2", "",
            "[[variants]]", 'group = "energie"', 'name = "fort"', *when_line("energie", "fort"), "intensity = 1.15", "density = 1.1", "",
            "[[variants]]", 'group = "arc"', 'name = "defaut"', "weight = 3", "",
            "[[variants]]", 'group = "arc"', 'name = "orchestre"', "weight = 2", 'arc = "orchestre"', "",
            "[[variants]]", 'group = "arc"', 'name = "direct"', 'arc = "direct"', "",
            "[[variants]]", 'group = "arc"', 'name = "montee"', 'arc = "montee"', ""]
    out.append("""\
[arcs.orchestre]
repeat_from = 1

[[arcs.orchestre.stages]]
choruses = 1
variants = [
  { weight = 1, intensity = 0.65, density = 0.9, instruments = { chords_program = 25 } },
]

[[arcs.orchestre.stages]]
choruses = 2
variants = [
  { weight = 2, intensity = 1.0 },
  { weight = 1, intensity = 1.1, density = 1.1 },
]

[[arcs.orchestre.stages]]
choruses = 1
variants = [
  { intensity = 1.35, density = 1.3, instruments = { chords_program = 27, percussion_bank = 128, percussion_program = 8 }, breaks = [{ start = -2, bars = 2, chance = 0.5, tracks = ["Chords", "Bass"], keep_steps = [0] }] },
]

[[arcs.orchestre.fall]]
intensity = 0.5
density = 0.5
instruments = { chords_program = 25 }
breaks = [{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }]

[arcs.direct]
repeat_from = 1

[[arcs.direct.stages]]
choruses = 2
variants = [
  { weight = 2, intensity = 0.9 },
  { weight = 1, intensity = 1.0 },
]

[[arcs.direct.stages]]
choruses = 1
variants = [
  { intensity = 1.25, density = 1.25, breaks = [{ start = -1, bars = 1, chance = 0.5, tracks = ["Chords", "Bass"] }] },
]

[[arcs.direct.fall]]
intensity = 0.8
density = 0.7
breaks = [{ start = -1, bars = 1, tracks = ["Chords", "Bass"], keep_steps = [0] }]

[arcs.montee]
repeat_from = 1

[[arcs.montee.stages]]
choruses = 1
variants = [
  { intensity = 0.55, density = 0.8 },
]

[[arcs.montee.stages]]
choruses = 1
variants = [
  { intensity = 0.8, density = 1.0 },
]

[[arcs.montee.stages]]
choruses = 1
variants = [
  { intensity = 1.0, density = 1.1 },
]

[[arcs.montee.stages]]
choruses = 1
variants = [
  { intensity = 1.3, density = 1.3, instruments = { chords_program = 27, percussion_bank = 128, percussion_program = 8 } },
]

[[arcs.montee.fall]]
intensity = 0.45
density = 0.5
instruments = { chords_program = 25 }
breaks = [{ start = -2, bars = 2, tracks = ["Chords", "Bass"], keep_steps = [0] }]
""")
    return "\n".join(out)


def percussion_header(data: dict[str, Any]) -> str:
    st = data["stats"]
    return "\n".join([
        f"# Batterie du profil `{ID}` (phase 021, N1) : GÉNÉRÉE par `specs/021-sous-styles/n1/generer.py`. Quatre origines, dites ici :",
        "#  - `train_beat` : motifs de la banque seulement (styles Band-in-a-Box « Train Beat », voir plus bas) ; le train beat du GMD v1.0.0 (fichier à 114 BPM, un batteur)",
        "#    n'y est plus joué depuis P4 (caisse claire à ~96 contre ≈ 45 dans la référence) ; la grosse caisse vient des mesures de la banque (R2 : 2,87 coups par mesure) ; ses relances restent ;",
        "#  - `ballad` (une part) : GMD `country`, fichier à 78 BPM (47 mesures, un autre batteur) : grosse caisse sur le 1, backbeat à la caisse claire",
        "#    sur 2 et 4 avec notes fantômes, charleston fermée sur les contretemps ;",
        "#  - `contemporary`, `two_step`, `ballad`, `train_beat` : motifs d'une mesure (grosse caisse, caisse claire ou cross-stick, charleston ou ride) mesurés",
        "#    dans les styles Band-in-a-Box du groupe (Groove2Groove ; poids = part des mesures du groupe ; vus dans ≥ 2 styles, 1 pour `train_beat` qui n'en a que deux ; les motifs sans timekeeper ou de moins de quatre attaques sont écartés ;",
        "#    `train_beat` : la caisse claire en croches ou doubles croches est le timekeeper, à la vélocité mesurée du motif (≈ 45, jeu aux balais séquencé), la grosse caisse (quatre temps ou 1 et 3, ≈ 80–87) au niveau 1, coups fantômes seulement au niveau 2 : la banque répète la même mesure),",
        "#    sur trois niveaux : 0 timekeeper, 1 + grosse caisse et caisse claire, 2 + charleston ouverte à la fréquence mesurée par pas (`probability`) ;",
        "#  - `bluegrass` : couples grosse caisse / caisse claire mesurés (part ≥ 3 %) sur une charleston en croches, et la mesure sans coup (7 %) ; batterie légère.",
        "# Les vélocités des patterns de la banque sont celles des voix (`delta_velocity` 0) : la banque est séquencée (vélocités de style), non mesurable en nuances.",
        "# `[[phrases]]` : groove tenu quatre mesures par pattern et alternance des deux premiers (règles de métier : la banque ne donne pas de suites de mesures).",
        f"# `[[fills]]` : relances du GMD country ({st['n_fill_files']} fichiers `fill`, 2 batteurs), groupées par longueur et pas de départ, seuil de L2 relâché à 2 fichiers par groupe",
        "# (trois groupes), recopiées pour chaque étiquette de sous-style sauf `bluegrass` (batterie légère, sans relance) ; `fills_none_weight` : valeur de service.",
    ])


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


CORPUS = """\
Batterie : Groove MIDI Dataset v1.0.0 (Google LLC), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/ : Jon Gillick, Adam Roberts, Jesse Engel, Douglas Eck, David Bamman, « Learning to Groove with Inverse Sequence Transformations », ICML 2019 ; style `country`, kit électronique Roland TD-11. Basse, comping et patterns de batterie par sous-style : agrégats (parts de mesures, degrés, vélocités et durées moyennes par pas) de la banque de référence du labo `references/styles/country_bluegrass` (phase 021, L2), côté Groove2Groove (Cífka, Şimşekli, Richard, 2020 ; sorties Band-in-a-Box de PG Music, CC BY-NC 4.0, statistiques seules : aucun fichier ni motif de plus d'une mesure commune de forme triviale n'entre dans le profil). Seuls des agrégats entrent dans le profil ; aucune mesure d'un enregistrement n'est copiée. Grilles, instruments, kits, arcs, mixage : règles de métier et formes communes écrites pour ce profil. Manifestes et mesures : harmonium_lab corpus/gmd, corpus/groove2groove, references/gmd-country, references/styles/country-*."""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--lab", type=Path, required=True)
    ap.add_argument("--out", type=Path, default=ROOT / "profiles")
    args = ap.parse_args()
    lab = args.lab
    lib = load_lab(lab)
    data = drum_data(lab, lib["motifs"], lib["stats"])
    bass: list[dict[str, Any]] = []
    bass_doc: dict[str, list[dict[str, Any]]] = {}
    comp: list[dict[str, Any]] = []
    phrases: list[dict[str, Any]] = []
    for s in SUBS:
        tpl, doc = bass_templates(s, lib["motifs"])
        bass += tpl
        bass_doc[s["name"]] = doc
        rows = comp_motifs(s, lib["motifs"])
        phrases += comp_phrases(rows, len(comp))
        comp += rows
    timing = H.voice_timing(["country"], ["country"], DEFAULT_BPM, lab=lab)
    notes = {v["note"] for v in data["voices"].values()}
    ctx = {"corpus": CORPUS, "bass": bass, "comp": comp, "comp_phrases": phrases,
           "performance": performance_toml(timing, notes)}
    out = args.out / ID
    pop = (ROOT / "profiles/gmd_pop")
    write(out / "profile.toml", profile_toml(ctx))
    write(out / "percussion.toml", B.percussion_toml(data, percussion_header(data), 24))
    write(out / "arc.toml", arc_toml())
    write(out / "session.toml", session_toml(ctx))
    write(out / "dynamics.toml", dynamics_toml((pop / "dynamics.toml").read_text()))
    write(out / "arrangement.toml", (pop / "arrangement.toml").read_text())
    write(out / "set.toml", (pop / "set.toml").read_text())
    write(out / "cells.toml", (pop / "cells.toml").read_text())
    (HERE / "mesures.json").write_text(json.dumps({"bass": bass_doc, "n_patterns": len(data["patterns"]), "n_phrases": len(data["phrases"]),
                                                    "n_fills": len(data["fills"]), "timing": {str(k): v for k, v in timing.items()}},
                                                   ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{ID} : {len(bass)} gabarits de basse, {len(comp)} motifs de comping, {len(data['patterns'])} patterns, "
          f"{len(data['phrases'])} phrases, {len(data['fills'])} relances")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
