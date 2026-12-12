//! N1 (phase 021) : contrat du profil distribué `gmd_country` (accompagnement country sous une grille, 4/4 droit), observé dans le
//! flux de `MeasureSnapshot` (principe VI) : cinq sous-styles (groupe de session `sous_style`, variantes nommées imposables),
//! basse fondamentale-quinte sur l'accord publié, comping dans l'accord, batterie de chaque sous-style (train beat du GMD,
//! backbeat, bluegrass léger), arc, habillage par graine.
//!
//! Basse et comping sont mesurés sur la banque de référence du labo (L2) ; le test ne vérifie que leur cohérence avec l'accord
//! publié et la forme de chaque sous-style, écrite en clair ci-dessous.
use std::collections::BTreeSet;

use harmonium_core::{
    StyleProfile, TuningParams,
    compose::TuneGenerator,
    params::MusicalParams,
    report::{MeasureSnapshot, NoteSnapshot},
    timeline::ChordContext,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ID: &str = "gmd_country";
const CHORDS: u8 = 1;
const BASS: u8 = 2;
const PERCUSSION: [u8; 2] = [3, 4];
/// Un chorus fait seize mesures (deux parties de huit) ; quatre chorus par air.
const CHORUS: usize = 16;
const TUNE: usize = 4 * CHORUS;
const STEPS: usize = 16;
/// Plage de tempo du profil : bluegrass lent (85) à bluegrass rapide (165), ballade à 70.
const BPM: (f32, f32) = (70.0, 165.0);
/// Sous-styles : nom, plage de tempo de la variante (centiles 10 et 90 des tempos nominaux du groupe Band-in-a-Box).
const SUBS: [(&str, (f32, f32)); 5] = [
    ("contemporary", (90.0, 140.0)),
    ("two_step", (100.0, 165.0)),
    ("ballad", (70.0, 120.0)),
    ("bluegrass", (85.0, 165.0)),
    ("train_beat", (110.0, 135.0)),
];
const TIMEKEEPERS: [u8; 3] = [42, 46, 51];

fn profile() -> TestResult<StyleProfile> {
    Ok(StyleProfile::named(ID)?)
}

fn stream_of(
    p: StyleProfile,
    seed: u64,
    bars: usize,
    density: u8,
    bpm: Option<f32>,
    forced: &[(&str, &str)],
) -> TestResult<Vec<MeasureSnapshot>> {
    let params = MusicalParams {
        bpm: bpm.unwrap_or(p.meter.default_bpm),
        bpm_explicit: bpm.is_some(),
        time_signature: p.meter.time_signature,
        swing_ratio: p.meter.default_swing_ratio,
        harmony_valence: p.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: density,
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

/// Sans arc : le niveau de densité de la batterie est celui du jeu (l'arc de chorus le remplace sinon).
fn plain_stream(name: &str, seed: u64, density: u8) -> TestResult<Vec<MeasureSnapshot>> {
    let mut p = profile()?;
    p.arc = None;
    stream_of(p, seed, TUNE, density, None, &[("sous_style", name), ("arc", "defaut")])
}

fn track(s: &MeasureSnapshot, id: u8) -> Vec<&NoteSnapshot> {
    s.notes.iter().filter(|n| n.track == id).collect()
}

fn percussion(s: &MeasureSnapshot) -> Vec<&NoteSnapshot> {
    s.notes.iter().filter(|n| PERCUSSION.contains(&n.track)).collect()
}

fn context_at(s: &MeasureSnapshot, step: usize) -> &ChordContext {
    &s.chord_changes[s.chord_changes.partition_point(|c| c.start_step <= step) - 1].context
}

/// Sons permis du comping : l'accord publié et ses tensions naturelles sans conflit (convention de `bass_voicings_tests`).
fn allowed_pcs(chord: &ChordContext) -> BTreeSet<u8> {
    let owned: Vec<u8> =
        chord.pitch_classes.iter().map(|pc| (pc + 12 - chord.root_pc) % 12).collect();
    let mut allowed: BTreeSet<u8> = chord.pitch_classes.iter().copied().collect();
    for (tension, same_degree) in [(2u8, &[1u8, 2, 3][..]), (5, &[5, 6][..]), (9, &[8, 9][..])] {
        if !owned.iter().any(|o| same_degree.contains(o) || (tension + 12 - o) % 12 == 1) {
            allowed.insert((chord.root_pc + tension) % 12);
        }
    }
    allowed
}

/// Attaques de la piste des accords d'une mesure : (pas, durée, hauteurs).
fn attacks(s: &MeasureSnapshot, id: u8) -> Vec<(usize, usize, Vec<u8>)> {
    let mut out: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    let mut notes = track(s, id);
    notes.sort_by_key(|n| (n.start_step, n.pitch));
    for n in notes {
        match out.last_mut() {
            Some((step, _, pitches)) if *step == n.start_step => pitches.push(n.pitch),
            _ => out.push((n.start_step, n.duration_steps, vec![n.pitch])),
        }
    }
    out
}

fn drawn(s: &MeasureSnapshot, group: &str) -> Option<String> {
    s.session.iter().find(|v| v.group == group).map(|v| v.name.clone())
}

#[test]
fn le_profil_est_une_boucle_droite_a_seize_pas_avec_cinq_sous_styles_nommes() -> TestResult {
    let p = profile()?;
    assert_eq!(p.meta.id, ID);
    assert_eq!(p.meter.steps_per_bar, STEPS);
    assert_eq!(
        (p.meter.min_bpm, p.meter.max_bpm, p.meter.default_swing_ratio),
        (BPM.0, BPM.1, 0.5)
    );
    assert!(p.fixed_tonality.is_none(), "la tonalité vient de la session et de l'hôte");
    let subs: Vec<_> = p.session.variants.iter().filter(|v| v.group == "sous_style").collect();
    let names: BTreeSet<&str> = subs.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, SUBS.iter().map(|s| s.0).collect::<BTreeSet<_>>());
    for v in &subs {
        // Chaque sous-style règle le tempo et les trois étiquettes ; un seul groupe règle le tempo.
        assert!(
            v.bpm.is_some() && v.comping.len() == 1 && v.percussion.len() == 1 && v.bass.len() == 1,
            "{}",
            v.name
        );
        assert!(
            v.comping[0].tag == v.name && v.percussion[0].tag == v.name && v.bass[0].tag == v.name,
            "{}",
            v.name
        );
    }
    assert_eq!(p.session.variants.iter().filter(|v| v.bpm.is_some()).count(), SUBS.len());
    // Les étiquettes de comping et de basse sont toutes portées par un sous-style : aucun motif orphelin.
    let tags: BTreeSet<String> = SUBS.iter().map(|s| s.0.to_owned()).collect();
    let chords = p.accompaniment.as_ref().ok_or("accompagnement du profil")?.chords.clone();
    let comping: BTreeSet<String> = chords.comping.iter().filter_map(|m| m.tag.clone()).collect();
    assert_eq!(comping, tags);
    Ok(())
}

#[test]
fn chaque_sous_style_impose_publie_sa_variante_et_joue_dans_sa_plage_de_tempo() -> TestResult {
    for (name, (lo, hi)) in SUBS {
        for seed in 1..=16u64 {
            let flow = stream_of(profile()?, seed, 4, 1, None, &[("sous_style", name)])?;
            let first = &flow[0];
            assert_eq!(drawn(first, "sous_style").as_deref(), Some(name), "{name} graine {seed}");
            assert!(
                (lo..=hi).contains(&first.tempo),
                "{name} graine {seed} : {} BPM hors de {lo}..{hi}",
                first.tempo
            );
            assert!((BPM.0..=BPM.1).contains(&first.tempo));
            assert!(flow.iter().all(|s| (s.swing_ratio - 0.5).abs() < 1e-6 && s.steps == STEPS));
        }
    }
    Ok(())
}

/// Variantes interdites par sous-style (couplage `when` du groupe), règles de métier de `n1/generer.py` : kit, énergie, comping.
/// Groupe puis variantes interdites.
type Banned = [(&'static str, &'static [&'static str]); 3];
const FORBIDDEN: [(&str, Banned); 5] = [
    ("contemporary", [("kit", &["balais"]), ("energie", &[]), ("comping", &["banjo"])]),
    ("two_step", [("kit", &["power"]), ("energie", &[]), ("comping", &[])]),
    ("ballad", [("kit", &["power"]), ("energie", &["fort"]), ("comping", &["banjo"])]),
    ("bluegrass", [("kit", &["balais", "power"]), ("energie", &[]), ("comping", &[])]),
    ("train_beat", [("kit", &["balais", "power"]), ("energie", &[]), ("comping", &[])]),
];

#[test]
fn le_groupe_sous_style_est_expose_et_couple_le_kit_l_energie_et_le_banjo() -> TestResult {
    let p = profile()?;
    assert_eq!(p.session.exposed, ["sous_style"]);
    for (sub, rules) in FORBIDDEN {
        let mut seen = BTreeSet::new();
        for seed in 1..=64u64 {
            let flow = stream_of(profile()?, seed, 1, 1, None, &[("sous_style", sub)])?;
            let first = &flow[0];
            assert_eq!(drawn(first, "sous_style").as_deref(), Some(sub), "{sub} graine {seed}");
            for (group, banned) in rules {
                let name = drawn(first, group).ok_or("groupe publié")?;
                assert!(
                    !banned.contains(&name.as_str()),
                    "{sub} graine {seed} : {group} = {name} interdit par `when`"
                );
                seen.insert((group, name));
            }
        }
        // Les variantes permises restent tirables : le couplage ne vide aucun groupe.
        for group in ["kit", "energie", "comping"] {
            let n = seen.iter().filter(|(g, _)| *g == group).count();
            assert!(n >= 2, "{sub} : {group} varie d'une graine à l'autre ({seen:?})");
        }
    }
    Ok(())
}

#[test]
fn une_variante_imposee_par_l_hote_l_emporte_sur_la_condition_du_sous_style() -> TestResult {
    let flow = stream_of(
        profile()?,
        3,
        2,
        1,
        None,
        &[("sous_style", "ballad"), ("kit", "power"), ("energie", "fort")],
    )?;
    assert_eq!(drawn(&flow[0], "sous_style").as_deref(), Some("ballad"));
    assert_eq!(drawn(&flow[0], "kit").as_deref(), Some("power"));
    assert_eq!(drawn(&flow[0], "energie").as_deref(), Some("fort"));
    Ok(())
}

#[test]
fn le_cadran_batterie_de_l_hote_change_le_nombre_d_attaques_sous_chaque_arc_et_sous_style()
-> TestResult {
    // Aucune variante d'arc ni de session ne fixe `percussion_density` : elle passerait devant le cadran de l'hôte.
    for (name, _) in SUBS {
        for arc in ["defaut", "orchestre", "direct", "montee"] {
            let attacks = |density: u8| -> TestResult<usize> {
                let mut total = 0;
                for seed in 1..=4u64 {
                    let flow = stream_of(
                        profile()?,
                        seed,
                        16,
                        density,
                        None,
                        &[("sous_style", name), ("arc", arc)],
                    )?;
                    total += flow.iter().map(|s| percussion(s).len()).sum::<usize>();
                }
                Ok(total)
            };
            let (a0, a1, a2) = (attacks(0)?, attacks(1)?, attacks(2)?);
            // `montee` ouvre sur une intensité de 0,55 qui peut ramener le cran 1 au niveau 0 (ballade) : croissance large.
            let strict = arc != "montee";
            assert!(
                a0 < a2 && a0 <= a1 && a1 <= a2 && (!strict || (a0 < a1 && a1 < a2)),
                "{name}/{arc} : attaques de batterie {a0}, {a1}, {a2} aux crans 0, 1, 2 : le cadran doit les faire croître"
            );
        }
    }
    Ok(())
}

#[test]
fn la_basse_joue_la_fondamentale_et_la_quinte_de_l_accord_publie_sur_son_premier_temps()
-> TestResult {
    for (name, _) in SUBS {
        let (mut fifths, mut roots) = (0usize, 0usize);
        for seed in 1..=8u64 {
            let flow = stream_of(profile()?, seed, TUNE, 1, None, &[("sous_style", name)])?;
            for (bar, snap) in flow.iter().enumerate() {
                for n in track(snap, BASS) {
                    let ctx =
                        format!("{name} graine {seed} mesure {} pas {}", bar + 1, n.start_step);
                    let chord = context_at(snap, n.start_step);
                    let own = (n.pitch % 12 + 12 - chord.bass_pc) % 12;
                    assert!(
                        own == 0 || own == 7,
                        "{ctx} : hauteur {} à l'intervalle {own} de {}",
                        n.pitch,
                        chord.chord_name
                    );
                    assert!(
                        (24..=52).contains(&n.pitch),
                        "{ctx} : hauteur {} hors de la fenêtre de basse",
                        n.pitch
                    );
                    if n.start_step == 0 {
                        assert_eq!(own, 0, "{ctx} : le premier temps joue la basse publiée");
                    }
                    roots += usize::from(own == 0);
                    fifths += usize::from(own == 7);
                }
            }
        }
        assert!(
            roots > 0 && fifths > 0,
            "{name} : {roots} fondamentales, {fifths} quintes (alternance attendue)"
        );
        if name == "two_step" || name == "bluegrass" {
            // Le two-step et le bluegrass alternent : la quinte pèse au moins un cinquième des notes (mesuré : 29 à 30 % des temps).
            assert!(
                fifths * 5 >= roots + fifths,
                "{name} : {fifths} quintes sur {}",
                roots + fifths
            );
        }
    }
    Ok(())
}

#[test]
fn le_comping_reste_dans_l_accord_publie_et_ses_tensions_naturelles() -> TestResult {
    let mut total = 0;
    for (name, _) in SUBS {
        for seed in [1u64, 2, 17] {
            let flow = stream_of(profile()?, seed, TUNE + 1, 1, None, &[("sous_style", name)])?;
            for (bar, snap) in flow.iter().enumerate().take(TUNE) {
                for (step, duration, pitches) in attacks(snap, CHORDS) {
                    let ctx = format!("{name} graine {seed} mesure {} pas {step}", bar + 1);
                    let current = context_at(snap, step);
                    let played: BTreeSet<u8> = pitches.iter().map(|p| p % 12).collect();
                    // Une attaque anticipée finit sur la barre et joue l'accord de la mesure suivante.
                    let chord =
                        if !played.is_subset(&allowed_pcs(current)) && step + duration == STEPS {
                            &flow[bar + 1].chord_changes[0].context
                        } else {
                            current
                        };
                    assert!(
                        played.is_subset(&allowed_pcs(chord)),
                        "{ctx} : {played:?} hors de {}",
                        chord.chord_name
                    );
                    total += 1;
                }
            }
        }
    }
    assert!(total > 1500, "{total} attaques de comping seulement");
    Ok(())
}

#[test]
fn le_bluegrass_joue_une_batterie_legere_sans_relance_et_les_autres_jouent_les_toms_du_gmd()
-> TestResult {
    // Bluegrass : charleston en croches, caisse claire en 2 et 4 ou en contretemps (mesuré dans la banque) ; les relances viennent
    // du GMD country (toms) et ne sont pas copiées pour cette étiquette.
    let toms = [43u8, 47, 50];
    let tom_bars = |name: &str| -> TestResult<usize> {
        let mut count = 0;
        for seed in 1..=8u64 {
            let flow = plain_stream(name, seed, 2)?;
            count += flow
                .iter()
                .filter(|s| percussion(s).iter().any(|n| toms.contains(&n.pitch)))
                .count();
        }
        Ok(count)
    };
    assert_eq!(tom_bars("bluegrass")?, 0, "relance aux toms en bluegrass");
    assert!(tom_bars("contemporary")? >= 4, "contemporary : relances aux toms du GMD absentes");
    for (name, _) in SUBS {
        let flow = plain_stream(name, 1, 1)?;
        let quiet = flow.iter().filter(|s| percussion(s).is_empty()).count();
        // Seules les mesures sans coup mesurées dans la banque (7 % du bluegrass, 4 à 6 % ailleurs) sont silencieuses.
        assert!(
            quiet * 4 <= flow.len(),
            "{name} : {quiet} mesures sans batterie sur {}",
            flow.len()
        );
    }
    Ok(())
}

#[test]
fn la_batterie_monte_du_timekeeper_a_l_ossature_puis_aux_notes_fantomes() -> TestResult {
    for (name, _) in SUBS {
        let mut counts = [0usize; 3];
        for density in [0u8, 1, 2] {
            for seed in [1u64, 2, 3] {
                let flow = plain_stream(name, seed, density)?;
                for (bar, snap) in flow.iter().enumerate() {
                    let notes = percussion(snap);
                    let ctx = format!("{name} graine {seed} densité {density} mesure {}", bar + 1);
                    assert!(notes.iter().all(|n| n.start_step < STEPS), "{ctx}");
                    if density == 0 {
                        // Densité 0 = timekeeper seul : la charleston ou le ride ; la caisse claire du train beat (banque) en est le timekeeper.
                        let allowed: &[u8] =
                            if name == "train_beat" { &[38, 42, 46, 51] } else { &TIMEKEEPERS };
                        assert!(
                            notes.iter().all(|n| allowed.contains(&n.pitch)),
                            "{ctx} : {:?}",
                            notes.iter().map(|n| n.pitch).collect::<BTreeSet<_>>()
                        );
                    }
                    counts[usize::from(density)] += notes.len();
                }
            }
        }
        assert!(
            counts[0] < counts[1] && counts[1] <= counts[2],
            "{name} : coups par densité {counts:?}"
        );
    }
    Ok(())
}

#[test]
fn le_train_beat_joue_la_caisse_claire_continue_aux_balais_sur_la_grosse_caisse_des_styles_train_beat()
-> TestResult {
    // Mesuré dans les styles Band-in-a-Box « Train Beat » (`C_VINCE`, `C_VINCE2` ; 021/P4, remesuré en 021/R2 avec la grosse caisse
    // General MIDI 35, que la première mesure ne lisait pas) : caisse claire en croches ou en doubles croches (9,0 coups par mesure,
    // vélocité 44,5 : balais séquencés) SUR une grosse caisse à 2,87 coups par mesure, vélocité 84,8 (`C_VINCE` aux quatre temps dans
    // 92,5 % de ses mesures, vélocité 87 ; `C_VINCE2` en 1 et 3 dans 92,3 %, vélocité 80). Hors relances (qui viennent du GMD), hors breaks.
    let (mut bars, mut grounded, mut kicks, mut kick_velocities, mut snare_velocities) =
        (0, 0, 0, Vec::new(), Vec::new());
    for seed in 1..=6u64 {
        let flow = plain_stream("train_beat", seed, 1)?;
        for snap in &flow {
            let notes = percussion(snap);
            let snares: Vec<_> = notes.iter().filter(|n| n.pitch == 38).collect();
            if snares.len() >= 6 {
                bars += 1;
                let on = |step: usize| notes.iter().any(|n| n.pitch == 36 && n.start_step == step);
                grounded += usize::from(on(0) && on(8));
                let bar_kicks: Vec<_> = notes.iter().filter(|n| n.pitch == 36).collect();
                kicks += bar_kicks.len();
                kick_velocities.extend(bar_kicks.iter().map(|n| usize::from(n.velocity)));
                snare_velocities.extend(snares.iter().map(|n| usize::from(n.velocity)));
            }
        }
    }
    assert!(bars >= 6 * TUNE / 2, "{bars} mesures de train beat sur {}", 6 * TUNE);
    assert!(
        grounded * 10 >= bars * 9,
        "{grounded} mesures avec la grosse caisse en 1 et 3 sur {bars}"
    );
    let per_bar = kicks as f64 / bars as f64;
    assert!(
        (2.0..=3.9).contains(&per_bar),
        "{per_bar:.2} coups de grosse caisse par mesure (banque : 2,87)"
    );
    let kick = kick_velocities.iter().sum::<usize>() / kick_velocities.len();
    assert!(
        (70..=100).contains(&kick),
        "vélocité moyenne de la grosse caisse {kick} (banque : 84,8)"
    );
    let snare = snare_velocities.iter().sum::<usize>() / snare_velocities.len();
    assert!(
        (35..=60).contains(&snare),
        "vélocité moyenne de la caisse claire {snare} (banque : 44,5)"
    );
    Ok(())
}

#[test]
fn le_backbeat_des_sous_styles_a_charleston_est_a_la_caisse_claire_sur_deux_et_quatre() -> TestResult
{
    // Mesuré (banque, 4 sources) : la mesure la plus fréquente a la caisse claire ou le cross-stick aux pas 4 et 12 et la charleston
    // en croches ; dans les groupes `contemporary` et `two_step` elle est jouée dans plus de la moitié des mesures de densité 1.
    for name in ["contemporary", "two_step"] {
        let (mut backbeat, mut bars) = (0, 0);
        for seed in 1..=6u64 {
            let flow = plain_stream(name, seed, 1)?;
            for snap in &flow {
                let hits: BTreeSet<usize> = percussion(snap)
                    .iter()
                    .filter(|n| matches!(n.pitch, 37 | 38))
                    .map(|n| n.start_step)
                    .collect();
                bars += 1;
                backbeat += usize::from(hits.contains(&4) && hits.contains(&12));
            }
        }
        assert!(backbeat * 2 >= bars, "{name} : backbeat dans {backbeat} mesures sur {bars}");
    }
    Ok(())
}

#[test]
fn l_arc_retombe_sur_une_batterie_au_timekeeper_et_un_stop_time() -> TestResult {
    for seed in [1u64, 2, 3, 17] {
        let flow = stream_of(
            profile()?,
            seed,
            TUNE,
            1,
            None,
            &[("sous_style", "contemporary"), ("arc", "defaut")],
        )?;
        let last = &flow[3 * CHORUS..];
        // Retombée : niveau 0, charleston seule (aucune grosse caisse) ; stop-time sur les deux dernières mesures.
        assert!(
            last.iter().all(|s| percussion(s).iter().all(|n| TIMEKEEPERS.contains(&n.pitch))),
            "graine {seed} : retombée au timekeeper"
        );
        for snap in &last[CHORUS - 2..] {
            assert!(
                snap.notes
                    .iter()
                    .filter(|n| n.track == CHORDS || n.track == BASS)
                    .all(|n| n.start_step == 0),
                "graine {seed} : stop-time"
            );
        }
    }
    Ok(())
}

#[test]
fn le_profil_rejoue_la_meme_graine_a_l_identique_et_seize_graines_different() -> TestResult {
    let a = stream_of(profile()?, 5, TUNE, 1, None, &[])?;
    let b = stream_of(profile()?, 5, TUNE, 1, None, &[])?;
    assert_eq!(serde_json::to_string(&a)?, serde_json::to_string(&b)?);
    let mut runs = BTreeSet::new();
    let mut subs = BTreeSet::new();
    for seed in 1..=16u64 {
        let flow = stream_of(profile()?, seed, 32, 1, None, &[])?;
        subs.insert(drawn(&flow[0], "sous_style"));
        runs.insert(serde_json::to_string(
            &flow.iter().map(|s| s.notes.clone()).collect::<Vec<_>>(),
        )?);
    }
    assert_eq!(runs.len(), 16, "{} suites de notes distinctes sur 16 graines", runs.len());
    assert!(subs.len() >= 3, "{} sous-styles sur 16 graines : {subs:?}", subs.len());
    Ok(())
}
