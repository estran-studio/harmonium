//! P1 (phase 021) : contrat des sous-styles du profil distribué `gmd_afrocuban`, observé dans le flux de
//! `MeasureSnapshot` (principe VI).
//!
//! Le profil déclare deux groupes exposés à l'hôte, `sous_style` (son, cha_cha, bolero, mambo, songo) et `clave`
//! (trois_deux, deux_trois, au_hasard) ; le sous-style règle le tempo, le kit, l'énergie, l'arc et les étiquettes de
//! comping, de batterie et de basse (`when`). Les attendus sont écrits en clair, d'après les plages de
//! `harmonium_lab references/styles/afrocuban-sous-styles.md` § 6 et les motifs de `profiles/gmd_afrocuban`.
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

const ID: &str = "gmd_afrocuban";
const CHORDS: u8 = 1;
const BASS: u8 = 2;
const PERCUSSION: [u8; 2] = [3, 4];
const BARS: usize = 16;
const CHORUSES: usize = 5;
const CLAVES: u8 = 75;
const GUIRO_SHORT: u8 = 73;
const GUIRO_LONG: u8 = 74;
const COWBELL: u8 = 56;
const BONGO_LOW: u8 = 61;
const MARACAS: u8 = 70;
const CONGAS: [u8; 3] = [62, 63, 64];

const SUB_STYLES: [&str; 5] = ["son", "cha_cha", "bolero", "mambo", "songo"];

/// Ce que `when` laisse tirer à un sous-style : (tempo bas, tempo haut, kits, énergies, arcs).
struct Allowed {
    bpm: (f32, f32),
    kits: &'static [&'static str],
    energies: &'static [&'static str],
    arcs: &'static [&'static str],
}

fn allowed(sub: &str) -> Allowed {
    match sub {
        "son" => Allowed {
            bpm: (105.0, 170.0),
            kits: &["standard", "room", "power", "jazz"],
            energies: &["doux", "soutenu"],
            arcs: &["classique", "orchestre"],
        },
        "cha_cha" => Allowed {
            bpm: (112.0, 135.0),
            kits: &["standard", "room", "jazz"],
            energies: &["doux", "soutenu"],
            arcs: &["cha_cha"],
        },
        "bolero" => Allowed {
            bpm: (80.0, 110.0),
            kits: &["standard", "room", "jazz", "balais"],
            energies: &["tres_doux", "doux"],
            arcs: &["bolero"],
        },
        "mambo" => Allowed {
            bpm: (120.0, 200.0),
            kits: &["standard", "room", "power"],
            energies: &["soutenu", "fort"],
            arcs: &["mambo", "mambo_cuivres"],
        },
        "songo" => Allowed {
            bpm: (105.0, 130.0),
            kits: &["standard", "room", "power", "jazz"],
            energies: &["doux", "soutenu"],
            arcs: &["songo"],
        },
        other => unreachable!("sous-style {other}"),
    }
}

/// Attaques d'un montuno de `son` : (toutes, obligatoires) ; les coups probabilistes sont facultatifs.
type Montuno = (&'static [usize], &'static [usize]);
/// Montunos du côté « trois » (autour des pas 0, 6, 12), écrits dans `profile.toml` (banque de 019, tags `sparse`,
/// `medium`, `dense`).
const MONTUNO_THREE: [Montuno; 6] = [
    (&[0, 6, 12], &[0, 6, 12]),
    (&[0, 8, 14], &[0, 8, 14]),
    (&[0, 6, 10, 12], &[0, 6, 10, 12]),
    (&[2, 6, 8, 12], &[2, 6, 8, 12]),
    (&[0, 2, 6, 8, 10, 12], &[0, 6, 10, 12]),
    (&[0, 3, 6, 8, 11, 12, 14], &[0, 6, 8, 12, 14]),
];
/// Montunos du côté « deux » (autour des pas 4, 8).
const MONTUNO_TWO: [Montuno; 6] = [
    (&[4, 8, 14], &[4, 8, 14]),
    (&[2, 6, 12], &[2, 6, 12]),
    (&[2, 4, 8, 14], &[2, 4, 8, 14]),
    (&[0, 4, 7, 10, 14], &[0, 4, 7, 10, 14]),
    (&[2, 4, 6, 8, 10, 14], &[2, 4, 8, 14]),
    (&[0, 2, 4, 7, 8, 12, 14], &[2, 4, 8, 14]),
];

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

fn attacks(s: &MeasureSnapshot, id: u8) -> BTreeSet<usize> {
    track(s, id).iter().map(|n| n.start_step).collect()
}

fn drum_steps(s: &MeasureSnapshot, pitch: u8) -> BTreeSet<usize> {
    s.notes
        .iter()
        .filter(|n| PERCUSSION.contains(&n.track) && n.pitch == pitch)
        .map(|n| n.start_step)
        .collect()
}

fn played(flow: &[MeasureSnapshot], pitches: &[u8]) -> usize {
    flow.iter()
        .map(|s| {
            s.notes
                .iter()
                .filter(|n| pitches.contains(&n.pitch) && PERCUSSION.contains(&n.track))
                .count()
        })
        .sum()
}

#[test]
fn les_groupes_exposes_et_leurs_variantes_sont_ceux_du_pilote() -> TestResult {
    let p = profile()?;
    assert_eq!(p.session.exposed, ["sous_style", "clave"]);
    let names = |group: &str| -> Vec<&str> {
        p.session.variants.iter().filter(|v| v.group == group).map(|v| v.name.as_str()).collect()
    };
    assert_eq!(names("sous_style"), SUB_STYLES);
    assert_eq!(names("clave"), ["trois_deux", "deux_trois", "au_hasard"]);
    assert_eq!((p.meter.min_bpm, p.meter.max_bpm), (80.0, 200.0));
    Ok(())
}

#[test]
fn chaque_sous_style_impose_regle_tempo_kit_energie_et_arc_dans_ses_plages() -> TestResult {
    for sub in SUB_STYLES {
        let rules = allowed(sub);
        let (mut kits, mut tempos) = (BTreeSet::new(), BTreeSet::new());
        for seed in 1..=16u64 {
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
                    (rules.bpm.0 - 0.5..=rules.bpm.1 + 0.5).contains(&s.tempo),
                    "{sub} graine {seed} mesure {} : tempo {} hors de {:?}",
                    s.index,
                    s.tempo,
                    rules.bpm
                );
            }
            kits.insert(kit);
            tempos.insert(first.tempo.round() as u32);
        }
        assert!(kits.len() >= 2, "{sub} : le kit varie d'une graine à l'autre ({kits:?})");
        assert!(tempos.len() >= 4, "{sub} : le tempo varie dans sa plage ({tempos:?})");
    }
    Ok(())
}

#[test]
fn le_bolero_impose_sur_seize_graines_reste_dans_la_plage_du_bolero() -> TestResult {
    let mut kits = BTreeSet::new();
    for seed in 1..=16u64 {
        let flow = stream(seed, BARS, &[("sous_style", "bolero")])?;
        for s in &flow {
            assert!(
                (80.0..=110.5).contains(&s.tempo),
                "graine {seed} : tempo {} hors 80–110",
                s.tempo
            );
            assert!(s.composition_bpm >= 79.5 && s.composition_bpm <= 110.5);
        }
        let kit = drawn(&flow[0], "kit");
        assert_ne!(kit, "power", "le bolero ne tire jamais le kit power");
        kits.insert(kit);
    }
    assert!(kits.contains("balais") || kits.len() >= 2, "{kits:?}");
    Ok(())
}

#[test]
fn sans_imposition_le_son_domine_et_les_cinq_sous_styles_sortent() -> TestResult {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for seed in 1..=64u64 {
        let flow = stream(seed, 1, &[])?;
        *counts.entry(drawn(&flow[0], "sous_style")).or_default() += 1;
    }
    assert_eq!(counts.len(), 5, "les cinq sous-styles sortent sur 64 graines : {counts:?}");
    let son = counts["son"];
    assert!(
        counts.iter().all(|(name, n)| name == "son" || *n < son),
        "`son` majoritaire : {counts:?}"
    );
    assert!(son >= 30, "`son` pèse 6 sur 10 : {son} sur 64");
    Ok(())
}

/// Claves jouées par la mesure : `Some(true)` côté « trois » (pas 0, 6, 12), `Some(false)` côté « deux » (4, 8).
fn clave_side(s: &MeasureSnapshot) -> Option<bool> {
    let steps = drum_steps(s, CLAVES);
    if steps == BTreeSet::from([0, 6, 12]) {
        Some(true)
    } else if steps == BTreeSet::from([4, 8]) {
        Some(false)
    } else {
        None
    }
}

#[test]
fn la_clave_imposee_decide_du_cote_des_phrases_quelle_que_soit_la_graine() -> TestResult {
    for (name, first_is_three) in [("trois_deux", true), ("deux_trois", false)] {
        for seed in 1..=16u64 {
            let flow = stream(seed, CHORUSES * BARS, &[("sous_style", "son"), ("clave", name)])?;
            assert_eq!(
                drawn(&flow[0], "clave"),
                name,
                "graine {seed} : `session` doit publier la clave"
            );
            for (i, s) in flow.iter().enumerate() {
                let expected = if i % 2 == 0 { first_is_three } else { !first_is_three };
                assert_eq!(
                    clave_side(s),
                    Some(expected),
                    "{name} graine {seed} mesure {} : claves aux pas {:?}",
                    s.index,
                    drum_steps(s, CLAVES)
                );
                // Comping : une mesure qui joue autre chose que le un est d'un seul côté de la clave.
                let comping = attacks(s, CHORDS);
                if comping.iter().any(|&step| step != 0) {
                    let (mine, other) = if expected {
                        (&MONTUNO_THREE, &MONTUNO_TWO)
                    } else {
                        (&MONTUNO_TWO, &MONTUNO_THREE)
                    };
                    let fits = |family: &[Montuno]| {
                        family.iter().any(|(all, required)| {
                            comping.iter().all(|step| all.contains(step))
                                && required.iter().all(|step| comping.contains(step))
                        })
                    };
                    assert!(
                        fits(mine) && !fits(other),
                        "{name} graine {seed} mesure {} : comping {comping:?} pas du côté de la clave",
                        s.index
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn seul_le_son_joue_la_clave_et_au_hasard_tire_les_deux_sens() -> TestResult {
    let mut firsts = BTreeSet::new();
    for seed in 1..=16u64 {
        let flow = stream(seed, 2 * BARS, &[("sous_style", "son"), ("clave", "au_hasard")])?;
        firsts.insert(clave_side(&flow[0]));
        for sub in SUB_STYLES.iter().filter(|s| **s != "son") {
            let other = stream(seed, BARS, &[("sous_style", sub)])?;
            assert_eq!(
                played(&other, &[CLAVES]),
                0,
                "{sub} graine {seed} : pas de clave dans ce sous-style"
            );
        }
    }
    assert_eq!(
        firsts,
        BTreeSet::from([Some(true), Some(false)]),
        "3-2 et 2-3 sortent sur 16 graines"
    );
    Ok(())
}

#[test]
fn chaque_sous_style_joue_ses_figures_de_percussion_et_sa_basse() -> TestResult {
    // (sous-style, hauteurs jouées sur 16 graines, pas de basse permis hors notes de passage)
    let figures: [(&str, &[u8], &[usize]); 4] = [
        ("cha_cha", &[GUIRO_SHORT, COWBELL], &[0, 4, 6, 8, 12, 14]),
        ("bolero", &[BONGO_LOW, MARACAS], &[0, 6, 8, 12, 14]),
        (
            "mambo",
            &[GUIRO_LONG, CONGAS[0], CONGAS[1], CONGAS[2]],
            &[0, 1, 2, 3, 4, 6, 8, 10, 11, 12, 14],
        ),
        ("songo", &[GUIRO_LONG, COWBELL], &[0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14]),
    ];
    for (sub, pitches, bass_steps) in figures {
        let (mut seen, mut outside) = (0usize, BTreeMap::new());
        for seed in 1..=16u64 {
            let flow = stream(seed, CHORUSES * BARS, &[("sous_style", sub)])?;
            seen += played(&flow, pitches);
            for s in &flow {
                for note in track(s, BASS) {
                    // Une note de passage (`passing`) tombe deux ou quatre pas avant l'attaque qu'elle approche.
                    // La dernière double croche approche l'accord de la mesure suivante.
                    let approach =
                        [2, 4].iter().any(|lead| bass_steps.contains(&(note.start_step + lead)));
                    if !bass_steps.contains(&note.start_step) && !approach && note.start_step != 15
                    {
                        *outside.entry(note.start_step).or_insert(0usize) += 1;
                    }
                }
            }
        }
        assert!(seen > 200, "{sub} : {seen} coups de {pitches:?} sur 16 graines");
        assert!(outside.is_empty(), "{sub} : basse hors des gabarits du sous-style {outside:?}");
    }
    Ok(())
}

/// 021/R2 : la grosse caisse du kit rejoue les motifs de MESURE de la banque (`kick_patterns` de Groove2Groove, des archives, de LMD et du GMD,
/// remesurés avec la grosse caisse GM 35), non des pas tirés un à un : une mesure sur deux au moins est l'un des trois motifs retenus du
/// sous-style (les autres mesures sont les densités faibles de l'arc, les relances et les breaks).
#[test]
fn la_grosse_caisse_du_kit_rejoue_les_motifs_de_mesure_de_la_banque() -> TestResult {
    const KICK: u8 = 36;
    let motifs: [(&str, [&[usize]; 3]); 4] = [
        ("cha_cha", [&[], &[0, 6, 8, 14], &[0, 6, 8]]),
        ("bolero", [&[0, 6, 8], &[], &[0, 6, 8, 12]]),
        ("mambo", [&[], &[0, 4, 8, 12], &[6, 12]]),
        ("songo", [&[3, 6, 11, 14], &[0, 3, 6, 8, 11, 14], &[0, 6, 8, 14]]),
    ];
    for (sub, known) in motifs {
        let known: Vec<BTreeSet<usize>> =
            known.iter().map(|m| m.iter().copied().collect()).collect();
        let (mut bars, mut matching, mut distinct) = (0usize, 0usize, BTreeSet::new());
        for seed in 1..=16u64 {
            for s in stream(seed, CHORUSES * BARS, &[("sous_style", sub)])? {
                let kick = drum_steps(&s, KICK);
                bars += 1;
                matching += usize::from(known.contains(&kick));
                distinct.insert(kick);
            }
        }
        assert!(
            matching * 2 >= bars,
            "{sub} : {matching} mesures sur {bars} jouent un motif de la banque"
        );
        assert!(
            known.iter().all(|m| distinct.contains(m)),
            "{sub} : les trois motifs de grosse caisse ne sortent pas tous ({} figures vues)",
            distinct.len()
        );
    }
    Ok(())
}

/// P2 : la percussion latine du `son` et du `songo` suit les figures mesurées (Groove2Groove, IEMP) : tumbao de conga aux pas 4, 12 et 14
/// (`son`), cloche sur les temps 1 et 3, et elle se tient au niveau de la source (vélocité moyenne de la conga).
#[test]
fn la_percussion_latine_du_son_et_du_songo_suit_les_figures_mesurees() -> TestResult {
    // (sous-style, pas de conga permis, pas de conga de chaque mesure, pas de cloche permis, vélocité moyenne minimale de la conga)
    let figures: [(&str, &[usize], &[usize], &[usize], f32); 2] = [
        ("son", &[2, 4, 10, 12, 14], &[4, 12], &[0, 4, 6, 8, 10, 12, 14], 60.0),
        ("songo", &[2, 4, 8, 10, 12, 14], &[4, 12], &[0, 6, 8, 14], 50.0),
    ];
    for (sub, conga_steps, conga_core, bell_steps, min_velocity) in figures {
        let (mut velocities, mut bars_without_bell) = (Vec::new(), 0usize);
        for seed in 1..=16u64 {
            for s in stream(seed, CHORUSES * BARS, &[("sous_style", sub)])? {
                let congas: BTreeSet<usize> =
                    CONGAS.iter().flat_map(|&c| drum_steps(&s, c)).collect();
                // Une relance de fin de chorus reprend la main au pas 13 : elle retire le coup du pas 14.
                assert!(
                    congas.iter().all(|step| conga_steps.contains(step)),
                    "{sub} graine {seed} mesure {} : conga aux pas {congas:?}",
                    s.index
                );
                assert!(
                    conga_core.iter().all(|step| congas.contains(step)),
                    "{sub} graine {seed} mesure {} : conga sans les pas {conga_core:?} ({congas:?})",
                    s.index
                );
                let bell = drum_steps(&s, COWBELL);
                assert!(
                    bell.iter().all(|step| bell_steps.contains(step)),
                    "{sub} : cloche aux pas {bell:?}"
                );
                bars_without_bell += usize::from(!(bell.contains(&0) && bell.contains(&8)));
                velocities.extend(
                    s.notes
                        .iter()
                        .filter(|n| PERCUSSION.contains(&n.track) && CONGAS.contains(&n.pitch))
                        .map(|n| f32::from(n.velocity)),
                );
            }
        }
        let mean = velocities.iter().sum::<f32>() / velocities.len() as f32;
        assert_eq!(bars_without_bell, 0, "{sub} : mesures sans cloche sur les temps 1 et 3");
        assert!(mean >= min_velocity, "{sub} : vélocité moyenne des congas {mean}");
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
    let c = stream(7, 2 * BARS, &[("sous_style", "bolero")])?;
    let d = stream(7, 2 * BARS, &[("sous_style", "mambo")])?;
    assert_ne!(format!("{c:?}"), format!("{d:?}"));
    Ok(())
}

/// Fondamentale du premier accord de chaque mesure de chaque boucle de la banque `sub` (étiquette = nom du sous-style).
fn bank(sub: &str) -> TestResult<Vec<Vec<i32>>> {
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
            (0..BARS)
                .map(|bar| {
                    ends.iter().find(|(end, _)| bar * 16 < *end).map_or(-1, |(_, root)| *root)
                })
                .collect()
        })
        .collect())
}

#[test]
fn chaque_sous_style_joue_les_boucles_de_sa_banque_et_la_progression_change_d_un_chorus_au_suivant()
-> TestResult {
    for sub in SUB_STYLES {
        let banque = bank(sub)?;
        assert!(banque.len() >= 3, "{sub} : une banque d'au moins trois boucles");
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

#[test]
fn le_bolero_est_une_chanson_sans_vamp_et_le_son_a_des_montunos() -> TestResult {
    // Huit mesures de suite sur deux fondamentales au plus : un vamp.
    let vamp =
        |roots: &Vec<i32>| roots.windows(8).any(|w| w.iter().collect::<BTreeSet<_>>().len() <= 2);
    assert!(
        bank("bolero")?.iter().all(|l| !vamp(l)),
        "le bolero n'a aucun vamp (3 % des fenêtres mesurées)"
    );
    for sub in ["son", "mambo", "cha_cha"] {
        assert!(bank(sub)?.iter().any(vamp), "{sub} : au moins une boucle finit sur un vamp");
    }
    // Une banque par sous-style : aucune n'est la copie d'une autre, hors songo (banque du son, sans source).
    for (a, b) in [
        ("bolero", "son"),
        ("bolero", "cha_cha"),
        ("bolero", "mambo"),
        ("son", "cha_cha"),
        ("cha_cha", "mambo"),
    ] {
        assert_ne!(bank(a)?, bank(b)?, "{a} et {b} ont la même banque");
    }
    assert_eq!(
        bank("songo")?,
        bank("son")?,
        "le songo joue la banque du son (aucune source propre)"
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
