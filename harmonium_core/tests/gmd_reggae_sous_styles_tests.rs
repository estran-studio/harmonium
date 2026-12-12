//! G4 (phase 021) : contrat des sous-styles du profil distribué `gmd_reggae`, observé dans le flux de `MeasureSnapshot`
//! (principe VI).
//!
//! Le profil déclare un groupe exposé à l'hôte, `sous_style` (`one_drop`, `rockers`, `steppers`), défini par l'endroit où tombe
//! la grosse caisse ; le sous-style règle le tempo, l'arc et les étiquettes de comping, de batterie et de basse (`when`).
//! Les attendus sont écrits en clair, d'après les références du labo (`harmonium_lab references/styles/reggae_<sous_style>.json`,
//! `reggae-sous-styles.json`) et les patterns de `profiles/gmd_reggae`.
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

const ID: &str = "gmd_reggae";
const CHORDS: u8 = 1;
const BASS: u8 = 2;
const PERCUSSION: [u8; 2] = [3, 4];
const KICK: u8 = 36;
const BARS: usize = 16;
const CHORUSES: usize = 4;

const SUB_STYLES: [&str; 3] = ["one_drop", "rockers", "steppers"];

/// Ce que `when` laisse tirer à un sous-style : plage de tempo (`session.toml`, groupe `tempo`) et arcs.
struct Allowed {
    bpm: (f32, f32),
    arcs: &'static [&'static str],
}

fn allowed(sub: &str) -> Allowed {
    match sub {
        "one_drop" => Allowed {
            bpm: (124.0, 140.0),
            arcs: &["defaut_one_drop", "orchestre_one_drop", "direct_one_drop", "montee_one_drop"],
        },
        "rockers" => Allowed {
            bpm: (110.0, 135.0),
            arcs: &["defaut_rockers", "orchestre_rockers", "direct_rockers", "montee_rockers"],
        },
        "steppers" => Allowed {
            bpm: (106.0, 130.0),
            arcs: &["defaut_steppers", "orchestre_steppers", "direct_steppers", "montee_steppers"],
        },
        other => unreachable!("sous-style {other}"),
    }
}

fn profile() -> TestResult<StyleProfile> {
    Ok(StyleProfile::load(format!("{}/../profiles/{ID}", env!("CARGO_MANIFEST_DIR")))?)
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

fn kick_steps(s: &MeasureSnapshot) -> BTreeSet<usize> {
    s.notes
        .iter()
        .filter(|n| PERCUSSION.contains(&n.track) && n.pitch == KICK)
        .map(|n| n.start_step)
        .collect()
}

#[test]
fn le_groupe_expose_et_ses_variantes_sont_ceux_du_profil() -> TestResult {
    let p = profile()?;
    assert_eq!(p.session.exposed, ["sous_style"]);
    let names = |group: &str| -> Vec<&str> {
        p.session.variants.iter().filter(|v| v.group == group).map(|v| v.name.as_str()).collect()
    };
    assert_eq!(names("sous_style"), SUB_STYLES);
    assert_eq!(names("tempo"), SUB_STYLES);
    assert_eq!((p.meter.min_bpm, p.meter.max_bpm), (106.0, 140.0));
    Ok(())
}

#[test]
fn chaque_sous_style_impose_regle_tempo_et_arc_dans_ses_plages() -> TestResult {
    for sub in SUB_STYLES {
        let rules = allowed(sub);
        let mut tempos = BTreeSet::new();
        let mut arcs = BTreeSet::new();
        for seed in 1..=16u64 {
            let flow = stream(seed, BARS, &[("sous_style", sub)])?;
            let first = &flow[0];
            assert_eq!(
                drawn(first, "sous_style"),
                sub,
                "graine {seed} : `session` doit publier le sous-style"
            );
            let arc = drawn(first, "arc");
            assert!(rules.arcs.contains(&arc.as_str()), "{sub} graine {seed} : arc {arc} interdit");
            for s in &flow {
                assert!(
                    (rules.bpm.0 - 0.5..=rules.bpm.1 + 0.5).contains(&s.tempo),
                    "{sub} graine {seed} mesure {} : tempo {} hors de {:?}",
                    s.index,
                    s.tempo,
                    rules.bpm
                );
            }
            tempos.insert(first.tempo.round() as u32);
            arcs.insert(arc);
        }
        assert!(tempos.len() >= 4, "{sub} : le tempo varie dans sa plage ({tempos:?})");
        assert!(arcs.len() >= 2, "{sub} : l'arc varie d'une graine à l'autre ({arcs:?})");
    }
    Ok(())
}

#[test]
fn sans_imposition_les_trois_sous_styles_sortent() -> TestResult {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for seed in 1..=64u64 {
        let flow = stream(seed, 1, &[])?;
        *counts.entry(drawn(&flow[0], "sous_style")).or_default() += 1;
    }
    assert_eq!(counts.len(), 3, "les trois sous-styles sortent sur 64 graines : {counts:?}");
    assert!(
        counts["one_drop"] > counts["steppers"] && counts["rockers"] > counts["steppers"],
        "`steppers` pèse 2 sur 8, `one_drop` et `rockers` 3 : {counts:?}"
    );
    Ok(())
}

/// Part des mesures où la grosse caisse tombe sur chaque temps : mesures qui jouent au moins une grosse caisse (le niveau de densité 0 de
/// l'exposition n'en joue aucune) et hors fins de phrase (les relances du GMD, d'une ou deux mesures, frappent les temps 2 et 4).
fn kick_share(sub: &str) -> TestResult<[f32; 4]> {
    let mut hits = [0usize; 4];
    let mut bars = 0usize;
    for seed in 1..=16u64 {
        let flow = stream(seed, CHORUSES * BARS, &[("sous_style", sub)])?;
        for s in &flow {
            let kicks = kick_steps(s);
            if kicks.is_empty() || s.index % 2 == 0 {
                continue;
            }
            bars += 1;
            for (i, step) in [0usize, 4, 8, 12].into_iter().enumerate() {
                hits[i] += usize::from(kicks.contains(&step));
            }
        }
    }
    Ok(hits.map(|h| h as f32 / bars as f32))
}

#[test]
fn la_grosse_caisse_definit_le_sous_style() -> TestResult {
    // one drop : rien sur le temps 1 ni sur 2 et 4, la grosse caisse tombe sur le 3.
    let one_drop = kick_share("one_drop")?;
    assert!(one_drop[2] > 0.9, "one drop : grosse caisse sur le temps 3 {one_drop:?}");
    assert!(
        one_drop[0] < 0.2 && one_drop[1] < 0.1 && one_drop[3] < 0.1,
        "one drop : pas de grosse caisse ailleurs {one_drop:?}"
    );
    // rockers : sur les temps 1 et 3, pas sur 2 et 4.
    let rockers = kick_share("rockers")?;
    assert!(rockers[0] > 0.8 && rockers[2] > 0.8, "rockers : temps 1 et 3 {rockers:?}");
    assert!(
        rockers[1] < 0.2 && rockers[3] < 0.2,
        "rockers : pas de grosse caisse sur 2 et 4 {rockers:?}"
    );
    // steppers : à chaque noire.
    let steppers = kick_share("steppers")?;
    assert!(steppers.iter().all(|share| *share > 0.8), "steppers : chaque noire {steppers:?}");
    Ok(())
}

#[test]
fn la_basse_ne_joue_que_les_pas_des_gabarits_du_sous_style() -> TestResult {
    let p = profile()?;
    let templates = &p.accompaniment.as_ref().ok_or("accompagnement")?.bass.templates;
    for sub in SUB_STYLES {
        let allowed: BTreeSet<usize> = templates
            .iter()
            .filter(|t| t.tag.as_deref() == Some(sub))
            .flat_map(|t| t.rhythm.iter().map(|h| h.step))
            .collect();
        assert!(!allowed.is_empty(), "{sub} : des gabarits de basse étiquetés");
        let (mut seen, mut outside) = (0usize, BTreeMap::new());
        for seed in 1..=16u64 {
            let flow = stream(seed, CHORUSES * BARS, &[("sous_style", sub)])?;
            for s in &flow {
                for note in track(s, BASS) {
                    seen += 1;
                    // Une note de passage tombe deux ou quatre pas avant l'attaque qu'elle approche ; la dernière double croche
                    // approche l'accord de la mesure suivante.
                    let approach =
                        [2, 4].iter().any(|lead| allowed.contains(&(note.start_step + lead)));
                    if !allowed.contains(&note.start_step) && !approach && note.start_step != 15 {
                        *outside.entry(note.start_step).or_insert(0usize) += 1;
                    }
                }
            }
        }
        assert!(seen > 400, "{sub} : {seen} notes de basse sur 16 graines");
        assert!(outside.is_empty(), "{sub} : basse hors des gabarits du sous-style {outside:?}");
    }
    Ok(())
}

/// Q1 (021) : le comping reggae avait trop d'attaques hors temps (0,88) et d'anticipations (0,27) ; les références du labo : 0,58 à 0,72
/// et 0,13 à 0,24. Les motifs mesurés par sous-style ne doivent pas y retomber.
#[test]
fn le_comping_ne_retombe_pas_dans_le_skank_pur_ni_les_anticipations() -> TestResult {
    for sub in SUB_STYLES {
        let (mut attacks, mut off_beat, mut anticipations) = (0usize, 0usize, 0usize);
        for seed in 1..=16u64 {
            let flow = stream(seed, CHORUSES * BARS, &[("sous_style", sub)])?;
            for s in &flow {
                let steps: BTreeSet<usize> =
                    track(s, CHORDS).iter().map(|n| n.start_step).collect();
                attacks += steps.len();
                off_beat += steps.iter().filter(|step| **step % 4 != 0).count();
                anticipations += steps.iter().filter(|step| **step >= 14).count();
            }
        }
        assert!(attacks > 800, "{sub} : {attacks} attaques de comping");
        let (off, antic) =
            (off_beat as f32 / attacks as f32, anticipations as f32 / attacks as f32);
        assert!((0.5..=0.82).contains(&off), "{sub} : part d'attaques hors temps {off}");
        assert!(antic <= 0.25, "{sub} : part d'anticipations {antic}");
    }
    Ok(())
}

#[test]
fn le_meme_sous_style_et_la_meme_graine_rejouent_a_l_identique() -> TestResult {
    for sub in SUB_STYLES {
        let a = stream(7, 2 * BARS, &[("sous_style", sub)])?;
        let b = stream(7, 2 * BARS, &[("sous_style", sub)])?;
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{sub}");
    }
    let c = stream(7, 2 * BARS, &[("sous_style", "one_drop")])?;
    let d = stream(7, 2 * BARS, &[("sous_style", "steppers")])?;
    assert_ne!(format!("{c:?}"), format!("{d:?}"));
    Ok(())
}

#[test]
fn la_grille_de_l_utilisateur_remplace_les_grilles_sous_chaque_sous_style() -> TestResult {
    let mut user = profile()?;
    let chord = LoopChord {
        degree: None,
        semitones: Some(9),
        quality: harmonium_core::theory::quality::Quality::parse("m7")?,
        bass: None,
        steps: Some(8 * 16),
    };
    for part in ["A", "B"] {
        user.harmony.parts.insert(
            part.into(),
            HarmonyPart::ChordLoop {
                loops: vec![ChordLoop {
                    weight: 1,
                    modes: Vec::new(),
                    tag: None,
                    chords: vec![chord.clone()],
                }],
                generated: Vec::new(),
            },
        );
    }
    user.validate()?;
    for sub in SUB_STYLES {
        let flow = stream_of(user.clone(), 3, 8, &[("sous_style", sub)])?;
        assert!(
            flow.iter().all(|s| s.chord_root_offset == 9),
            "{sub} : la grille de l'utilisateur joue seule"
        );
    }
    Ok(())
}
