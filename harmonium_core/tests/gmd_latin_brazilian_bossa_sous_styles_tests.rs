//! G2 (phase 021) : contrat des sous-styles du profil distribué `gmd_latin_brazilian_bossa`, observé dans le flux de
//! `MeasureSnapshot` (principe VI).
//!
//! Le profil déclare un groupe exposé à l'hôte, `sous_style` (`bossa`, `slow_bossa`) ; le sous-style règle le tempo, le
//! kit, l'énergie, l'arc et les étiquettes de comping, de batterie, de basse et d'harmonie (`when`). Les attendus sont
//! écrits en clair, d'après les plages de `harmonium_lab references/styles/bossa-sous-styles.md` et les banques de
//! `profiles/gmd_latin_brazilian_bossa` (voir `specs/021-sous-styles/g2-bossa.md`).
use std::collections::{BTreeMap, BTreeSet};

use harmonium_core::{
    StyleProfile, TuningParams,
    compose::TuneGenerator,
    params::MusicalParams,
    report::{MeasureSnapshot, NoteSnapshot},
    style_profile::{ChordLoop, HarmonyPart, LoopChord},
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ID: &str = "gmd_latin_brazilian_bossa";
const BASS: u8 = 2;
const BARS: usize = 16;
const CHORUSES: usize = 5;
const SUB_STYLES: [&str; 2] = ["bossa", "slow_bossa"];

/// Ce que `when` laisse tirer à un sous-style : (tempo bas, tempo haut, kits, énergies, arcs).
struct Allowed {
    bpm: (f32, f32),
    kits: &'static [&'static str],
    energies: &'static [&'static str],
    arcs: &'static [&'static str],
}

fn allowed(sub: &str) -> Allowed {
    match sub {
        "bossa" => Allowed {
            bpm: (122.0, 180.0),
            kits: &["standard", "room", "jazz", "balais"],
            energies: &["doux", "moyen", "plein"],
            arcs: &["intime", "charleston", "orchestre"],
        },
        "slow_bossa" => Allowed {
            bpm: (80.0, 112.0),
            kits: &["standard", "room", "balais"],
            energies: &["tres_doux", "doux"],
            arcs: &["lent", "lent_orchestre"],
        },
        other => unreachable!("sous-style {other}"),
    }
}

fn profile() -> TestResult<StyleProfile> {
    Ok(StyleProfile::named(ID)?)
}

/// `bars` mesures de la graine `seed`, avec les variantes `(groupe, nom)` imposées.
fn stream(seed: u64, bars: usize, forced: &[(&str, &str)]) -> TestResult<Vec<MeasureSnapshot>> {
    stream_of(profile()?, seed, bars, forced)
}

fn stream_of(
    p: StyleProfile,
    seed: u64,
    bars: usize,
    forced: &[(&str, &str)],
) -> TestResult<Vec<MeasureSnapshot>> {
    let params = MusicalParams {
        bpm: p.meter.default_bpm,
        time_signature: p.meter.time_signature,
        swing_ratio: p.meter.default_swing_ratio,
        harmony_valence: p.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: 1,
        ..Default::default()
    };
    let mut g = TuneGenerator::new(params, TuningParams { profile: p });
    for (group, name) in forced {
        g.force_session_variant_named(group, name)?;
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Ok((1..=bars)
        .map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, &mut rng)))
        .collect())
}

fn drawn(s: &MeasureSnapshot, group: &str) -> String {
    s.session.iter().find(|v| v.group == group).map(|v| v.name.clone()).unwrap_or_default()
}

fn track(s: &MeasureSnapshot, id: u8) -> Vec<&NoteSnapshot> {
    s.notes.iter().filter(|n| n.track == id).collect()
}

#[test]
fn le_groupe_expose_et_ses_variantes_sont_ceux_du_profil() -> TestResult {
    let p = profile()?;
    assert_eq!(p.session.exposed, ["sous_style"]);
    let names: Vec<&str> = p
        .session
        .variants
        .iter()
        .filter(|v| v.group == "sous_style")
        .map(|v| v.name.as_str())
        .collect();
    assert_eq!(names, SUB_STYLES);
    assert_eq!((p.meter.min_bpm, p.meter.max_bpm), (80.0, 180.0));
    Ok(())
}

#[test]
fn chaque_sous_style_impose_regle_tempo_kit_energie_et_arc_dans_ses_plages() -> TestResult {
    for sub in SUB_STYLES {
        let rules = allowed(sub);
        let (mut kits, mut tempos, mut arcs) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for seed in 1..=24u64 {
            let flow = stream(seed, BARS, &[("sous_style", sub)])?;
            let first = &flow[0];
            assert_eq!(
                drawn(first, "sous_style"),
                sub,
                "graine {seed} : `session` doit publier le sous-style"
            );
            let (kit, energy, arc) =
                (drawn(first, "kit"), drawn(first, "energie"), drawn(first, "arc"));
            assert!(rules.kits.contains(&kit.as_str()), "{sub} graine {seed} : kit {kit} interdit");
            assert!(
                rules.energies.contains(&energy.as_str()),
                "{sub} graine {seed} : énergie {energy} interdite"
            );
            assert!(rules.arcs.contains(&arc.as_str()), "{sub} graine {seed} : arc {arc} interdit");
            for s in &flow {
                assert!(
                    (rules.bpm.0 - 4.5..=rules.bpm.1 + 4.5).contains(&s.tempo),
                    "{sub} graine {seed} mesure {} : tempo {} hors de {:?} (± 4 BPM d'arousal)",
                    s.index,
                    s.tempo,
                    rules.bpm
                );
            }
            kits.insert(kit);
            arcs.insert(arc);
            tempos.insert(first.tempo.round() as u32);
        }
        assert!(kits.len() >= 2, "{sub} : le kit varie d'une graine à l'autre ({kits:?})");
        assert!(arcs.len() >= 2, "{sub} : l'arc varie d'une graine à l'autre ({arcs:?})");
        assert!(tempos.len() >= 6, "{sub} : le tempo varie dans sa plage ({tempos:?})");
    }
    Ok(())
}

#[test]
fn le_sous_style_lent_est_plus_lent_que_la_bossa_et_aucun_ne_chevauche_l_autre() -> TestResult {
    let tempo = |sub: &str, seed: u64| -> TestResult<f32> {
        Ok(stream(seed, 1, &[("sous_style", sub)])?[0].composition_bpm)
    };
    let (mut slow, mut medium) = (Vec::new(), Vec::new());
    for seed in 1..=24u64 {
        slow.push(tempo("slow_bossa", seed)?);
        medium.push(tempo("bossa", seed)?);
    }
    let fastest_slow = slow.iter().copied().fold(f32::MIN, f32::max);
    let slowest_bossa = medium.iter().copied().fold(f32::MAX, f32::min);
    assert!(fastest_slow <= 112.0, "slow_bossa : {fastest_slow} BPM");
    assert!(slowest_bossa >= 122.0, "bossa : {slowest_bossa} BPM");
    Ok(())
}

#[test]
fn sans_imposition_la_bossa_domine_et_les_deux_sous_styles_sortent() -> TestResult {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for seed in 1..=64u64 {
        let flow = stream(seed, 1, &[])?;
        *counts.entry(drawn(&flow[0], "sous_style")).or_default() += 1;
    }
    assert_eq!(counts.len(), 2, "les deux sous-styles sortent sur 64 graines : {counts:?}");
    assert!(counts["bossa"] > counts["slow_bossa"], "`bossa` majoritaire : {counts:?}");
    assert!(counts["bossa"] >= 36, "`bossa` pèse 3 sur 4 : {} sur 64", counts["bossa"]);
    Ok(())
}

/// Les grilles de `slow_bossa` ne changent d'accord qu'à la mesure : certains de ses gabarits de basse (motifs de Groove2Groove) n'attaquent pas le pas 8, un changement
/// à la blanche resterait sans basse (celui de `bossa` est couvert par `gmd_latin_brazilian_bossa_profile_tests`).
#[test]
fn les_grilles_du_sous_style_lent_ne_changent_d_accord_qu_a_la_mesure() -> TestResult {
    for seed in 1..=8u64 {
        for s in stream(seed, CHORUSES * BARS, &[("sous_style", "slow_bossa")])? {
            for change in &s.chord_changes {
                assert_eq!(
                    change.start_step, 0,
                    "slow_bossa graine {seed} mesure {} : changement d'accord à la blanche",
                    s.index
                );
            }
        }
    }
    Ok(())
}

/// La basse de chaque sous-style : `bossa` joue toujours le un (gabarits de 019 et deux motifs de Groove2Groove), `slow_bossa` le saute dans une
/// mesure sur cinq environ (G2G, 36 pièces : la basse saute le un dans 28 % des mesures ; 21 % des gabarits écrits).
#[test]
fn la_basse_du_sous_style_lent_saute_parfois_le_un_et_celle_de_la_bossa_jamais() -> TestResult {
    let skipped = |sub: &str| -> TestResult<(usize, usize)> {
        let (mut skipped, mut bars) = (0, 0);
        for seed in 1..=16u64 {
            for s in stream(seed, CHORUSES * BARS, &[("sous_style", sub)])? {
                let bass = track(&s, BASS);
                // Une mesure sans basse est un break de l'arc (stop-time) : pas une mesure de gabarit.
                if bass.is_empty() {
                    continue;
                }
                bars += 1;
                skipped += usize::from(bass.iter().all(|n| n.start_step != 0));
            }
        }
        Ok((skipped, bars))
    };
    let (bossa, bossa_bars) = skipped("bossa")?;
    assert_eq!(
        bossa, 0,
        "la bossa joue le un dans chaque mesure de gabarit ({bossa} sur {bossa_bars})"
    );
    let (slow, slow_bars) = skipped("slow_bossa")?;
    assert!(
        slow * 100 >= slow_bars * 5 && slow * 100 <= slow_bars * 45,
        "slow_bossa : {slow} mesures sans le un sur {slow_bars} (attendu 5 à 45 %)"
    );
    Ok(())
}

#[test]
fn le_meme_sous_style_et_la_meme_graine_rejouent_a_l_identique() -> TestResult {
    for sub in SUB_STYLES {
        let a = stream(7, 2 * BARS, &[("sous_style", sub)])?;
        let b = stream(7, 2 * BARS, &[("sous_style", sub)])?;
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{sub}");
    }
    let c = stream(7, 2 * BARS, &[("sous_style", "bossa")])?;
    let d = stream(7, 2 * BARS, &[("sous_style", "slow_bossa")])?;
    assert_ne!(format!("{c:?}"), format!("{d:?}"));
    Ok(())
}

/// Fondamentale du premier accord de chaque mesure de chaque boucle de la banque `sub` (étiquette = nom du sous-style), et nombre d'accords de
/// la boucle.
fn bank(sub: &str) -> TestResult<Vec<(Vec<i32>, usize)>> {
    let p = profile()?;
    let HarmonyPart::ChordLoop { loops, .. } = &p.harmony.parts["Grille"] else {
        return Err("la partie Grille n'est pas une boucle d'accords".into());
    };
    Ok(loops
        .iter()
        .filter(|l| l.tag.as_deref() == Some(sub))
        .map(|l| {
            // Chaque accord couvre `steps` pas ; la mesure `bar` prend l'accord qui couvre son premier pas.
            let mut ends = Vec::new();
            let mut end = 0;
            for chord in &l.chords {
                end += chord.steps.unwrap_or(4);
                ends.push((end, i32::from(chord.semitones.unwrap_or(0))));
            }
            let roots = (0..BARS)
                .map(|bar| {
                    ends.iter().find(|(end, _)| bar * 16 < *end).map_or(-1, |(_, root)| *root)
                })
                .collect();
            (roots, l.chords.len())
        })
        .collect())
}

#[test]
fn chaque_sous_style_joue_les_boucles_de_sa_banque_et_la_progression_change_d_un_chorus_au_suivant()
-> TestResult {
    for (sub, min_loops) in [("bossa", 5), ("slow_bossa", 3)] {
        let banque: Vec<Vec<i32>> = bank(sub)?.into_iter().map(|(roots, _)| roots).collect();
        assert!(banque.len() >= min_loops, "{sub} : une banque d'au moins {min_loops} boucles");
        assert!(banque.iter().all(|l| l.len() == BARS), "{sub} : seize mesures par boucle");
        let (mut seen, mut pairs, mut changes) = (BTreeSet::new(), 0, 0);
        for seed in 1..=8u64 {
            let flow = stream(seed, CHORUSES * BARS, &[("sous_style", sub)])?;
            let mut previous: Option<Vec<i32>> = None;
            for n in 0..CHORUSES {
                let roots: Vec<i32> =
                    flow[n * BARS..(n + 1) * BARS].iter().map(|s| s.chord_root_offset).collect();
                assert!(
                    banque.contains(&roots),
                    "{sub} graine {seed} chorus {} : {roots:?} n'est pas une boucle de la banque",
                    n + 1
                );
                if let Some(before) = &previous {
                    pairs += 1;
                    changes += usize::from(*before != roots);
                }
                seen.insert(roots.clone());
                previous = Some(roots);
            }
        }
        assert!(seen.len() >= 3, "{sub} : {} grilles sur 40 chorus", seen.len());
        assert!(changes * 2 >= pairs, "{sub} : la grille change {changes} fois sur {pairs}");
    }
    Ok(())
}

/// La grille de la bossa est riche (rythme harmonique mesuré par la banque : 1,2 changement d'accord par mesure, jamais un vamp de huit mesures) ;
/// celle du sous-style lent change moins vite ; aucune banque n'est la copie de l'autre.
#[test]
fn la_grille_de_la_bossa_est_riche_sans_vamp_et_celle_du_sous_style_lent_change_moins_vite()
-> TestResult {
    let mean_chords = |sub: &str| -> TestResult<f64> {
        let b = bank(sub)?;
        Ok(b.iter().map(|(_, n)| *n as f64).sum::<f64>() / b.len() as f64)
    };
    let (bossa, slow) = (mean_chords("bossa")?, mean_chords("slow_bossa")?);
    assert!(
        bossa >= 17.0,
        "bossa : {bossa} accords par boucle de seize mesures (≥ 1,06 par mesure)"
    );
    assert!(slow < bossa, "le sous-style lent change moins vite : {slow} contre {bossa}");
    // Huit mesures de suite sur deux fondamentales au plus : un vamp.
    let vamp =
        |roots: &Vec<i32>| roots.windows(8).any(|w| w.iter().collect::<BTreeSet<_>>().len() <= 2);
    for sub in SUB_STYLES {
        assert!(
            bank(sub)?.iter().all(|(roots, _)| !vamp(roots)),
            "{sub} : aucun vamp (5 % des fenêtres mesurées)"
        );
    }
    assert_ne!(
        bank("bossa")?.iter().map(|(r, _)| r.clone()).collect::<Vec<_>>(),
        bank("slow_bossa")?.iter().map(|(r, _)| r.clone()).collect::<Vec<_>>(),
        "bossa et slow_bossa ont la même banque"
    );
    Ok(())
}

/// Training remplace `harmony.parts` par la grille de l'utilisateur (une boucle sans étiquette) et garde `[session]` : le profil
/// reste valide, la grille joue à chaque chorus sous chaque sous-style, jamais une boucle de la banque.
#[test]
fn la_grille_de_l_utilisateur_remplace_la_banque_sous_chaque_sous_style() -> TestResult {
    let mut user = profile()?;
    let chord = LoopChord {
        degree: None,
        semitones: Some(9),
        quality: harmonium_core::theory::quality::Quality::parse("m7")?,
        bass: None,
        steps: Some(BARS * 16),
    };
    user.harmony.parts.insert(
        "Grille".into(),
        HarmonyPart::ChordLoop {
            loops: vec![ChordLoop { weight: 1, modes: Vec::new(), tag: None, chords: vec![chord] }],
            generated: Vec::new(),
        },
    );
    user.validate()?;
    for sub in SUB_STYLES {
        let flow = stream_of(user.clone(), 3, CHORUSES * BARS, &[("sous_style", sub)])?;
        assert!(
            flow.iter().all(|s| s.chord_root_offset == 9),
            "{sub} : la grille de l'utilisateur joue seule"
        );
    }
    Ok(())
}
