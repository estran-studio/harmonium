//! E19 : changer une variante d'habillage (instrument du comping, de la basse, kit…) ou en tirer
//! de nouvelles à la frontière de chorus suivante, sans repartir de la mesure 1.
//!
//! La fixture `grille_habillage` (blues de douze mesures, quatre chorus par air) porte neuf
//! groupes : `tempo` (tempo et swing), `tonalite`, `comping`, `basse`, `kit`, `voicing`,
//! `registre`, `energie` et `arc` règlent chacun un aspect. Les tests pilotent le générateur
//! comme l'hôte : la tête de lecture est un numéro de mesure passé à la commande, les mesures
//! déjà composées au-delà de la frontière sont recomposées avec le même RNG.
use harmonium_core::{
    StyleProfile, TuningParams,
    compose::{SessionVariant, TuneGenerator},
    odin::{OdinTrackSpec, OdinZone},
    params::MusicalParams,
    report::MeasureSnapshot,
    timeline::TrackId,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLUES: usize = 12;
const BARS: usize = 60;

fn fixture() -> TestResult<StyleProfile> {
    Ok(StyleProfile::load(format!(
        "{}/../tests/fixtures/profiles/grille_habillage",
        env!("CARGO_MANIFEST_DIR")
    ))?)
}

fn generator(profile: &StyleProfile) -> TuneGenerator {
    let params = MusicalParams {
        bpm: profile.meter.default_bpm,
        time_signature: profile.meter.time_signature,
        swing_ratio: profile.meter.default_swing_ratio,
        harmony_valence: profile.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: 1,
        ..Default::default()
    };
    TuneGenerator::new(params, TuningParams { profile: profile.clone() })
}

/// Générateur et RNG prêts à composer `seed`.
fn session(profile: &StyleProfile, seed: u64) -> (TuneGenerator, ChaCha8Rng) {
    (generator(profile), ChaCha8Rng::seed_from_u64(seed))
}

fn compose(
    g: &mut TuneGenerator,
    rng: &mut ChaCha8Rng,
    bars: std::ops::RangeInclusive<usize>,
) -> Vec<MeasureSnapshot> {
    bars.map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, rng))).collect()
}

fn named(s: &MeasureSnapshot, group: &str) -> String {
    s.session.iter().find(|v| v.group == group).map(|v| v.name.clone()).unwrap_or_default()
}

fn program(name: &str, profile: &StyleProfile, group: &str) -> TestResult<Option<u8>> {
    let variant = profile
        .session
        .variants
        .iter()
        .find(|v| v.group == group && v.name == name)
        .ok_or("variante de la fixture")?;
    Ok(variant.instruments.and_then(|i| i.chords_program.or(i.bass_program)))
}

/// Mesure du `snapshot` privée de ce que le changement d'habillage peut toucher.
fn undressed(s: &MeasureSnapshot) -> String {
    json(&MeasureSnapshot { instruments: None, session: Vec::new(), ..s.clone() })
}

/// Représentation comparable d'une mesure (`MeasureSnapshot` n'implémente pas `PartialEq`).
fn json(s: &MeasureSnapshot) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

fn jsons(flow: &[MeasureSnapshot]) -> Vec<String> {
    flow.iter().map(json).collect()
}

/// Une graine dont l'arc est celui du profil (aucun programme par chorus) et dont le comping
/// n'est pas `target` ; le tirage de la graine est lu sur la première mesure.
fn plain_seed(profile: &StyleProfile, target: &str) -> TestResult<u64> {
    for seed in 1..=128 {
        let (mut g, mut rng) = session(profile, seed);
        let first = compose(&mut g, &mut rng, 1..=1);
        if named(&first[0], "arc") == "exposition" && named(&first[0], "comping") != target {
            return Ok(seed);
        }
    }
    Err("aucune graine à l'arc de profil parmi 128".into())
}

/// Premier changement de chorus ou d'air après `after`, lu dans le flux composé : la frontière
/// attendue d'un changement à chaud.
fn expected_boundary(flow: &[MeasureSnapshot], after: usize) -> TestResult<usize> {
    let chorus = |bar: usize| -> TestResult<(usize, usize)> {
        let position = flow[bar - 1].position.ok_or("position de la mesure")?;
        Ok((position.tune_index, position.chorus()))
    };
    (after + 1..=flow.len())
        .find(|&bar| chorus(bar).ok() != chorus(bar - 1).ok())
        .ok_or_else(|| "aucune frontière dans le flux".into())
}

#[test]
fn le_changement_d_instrument_prend_effet_a_la_frontiere_de_chorus_sans_rejeu() -> TestResult {
    let profile = fixture()?;
    let target = "orgue";
    let seed = plain_seed(&profile, target)?;
    let organ = program(target, &profile, "comping")?;

    let (mut reference, mut rng) = session(&profile, seed);
    let linear = compose(&mut reference, &mut rng, 1..=BARS);
    let before = linear[0].instruments.and_then(|i| i.chords_program);
    assert_ne!(before, organ, "le comping tiré n'est pas déjà l'orgue");
    assert!(linear.iter().all(|s| s.instruments.and_then(|i| i.chords_program) == before));

    // La tête de lecture est à la mesure 11 ; le générateur a composé jusqu'à la 14, au-delà de
    // la frontière (la mesure 13 ouvre le chorus 2).
    let (mut g, mut rng) = session(&profile, seed);
    let mut heard = compose(&mut g, &mut rng, 1..=14);
    let boundary = g.force_session_variant_named_at("comping", target, 11)?;
    assert_eq!(boundary, BLUES + 1);
    assert_eq!(boundary, expected_boundary(&linear, 11)?);
    // L'hôte jette les mesures composées à partir de la frontière et les recompose.
    heard.truncate(boundary - 1);
    heard.extend(compose(&mut g, &mut rng, boundary..=BARS));

    assert_eq!(heard.len(), BARS);
    for (bar, (changed, original)) in heard.iter().zip(&linear).enumerate() {
        let bar = bar + 1;
        assert_eq!(changed.index, bar);
        if bar < boundary {
            assert_eq!(
                json(changed),
                json(original),
                "mesure {bar} : d'avant la frontière, inchangée"
            );
        } else {
            assert_eq!(
                changed.instruments.and_then(|i| i.chords_program),
                organ,
                "mesure {bar} : l'orgue joue le comping dès la frontière"
            );
            assert_eq!(named(changed, "comping"), target, "mesure {bar} : variante publiée");
            assert_eq!(
                undressed(changed),
                undressed(original),
                "mesure {bar} : notes, tempo, tonalité, accords et position sont ceux de la \
                 séance sans changement (la mélodie et la RNG n'ont pas bougé)"
            );
        }
        // Les autres groupes tiennent, sur toutes les mesures.
        for other in ["tempo", "tonalite", "basse", "kit", "voicing", "registre", "energie", "arc"]
        {
            assert_eq!(named(changed, other), named(original, other), "{other}");
        }
        assert_eq!(
            changed.instruments.map(|i| (i.bass_program, i.percussion_program)),
            original.instruments.map(|i| (i.bass_program, i.percussion_program)),
            "basse et kit gardent leur programme"
        );
    }
    Ok(())
}

#[test]
fn la_frontiere_est_le_prochain_debut_de_chorus_ou_d_air() -> TestResult {
    let profile = fixture()?;
    let (mut g, mut rng) = session(&profile, 3);
    let flow = compose(&mut g, &mut rng, 1..=BARS);
    for after in 1..BARS - BLUES {
        assert_eq!(
            g.session_boundary_after(after),
            expected_boundary(&flow, after)?,
            "tête de lecture à la mesure {after}"
        );
    }
    // Sur la dernière mesure composée de l'air, c'est le début de l'air suivant.
    assert!(g.session_boundary_after(BARS) > BARS);
    Ok(())
}

#[test]
fn le_seek_rejoue_le_changement_a_la_meme_mesure() -> TestResult {
    let profile = fixture()?;
    let seed = plain_seed(&profile, "orgue")?;
    let (mut g, mut rng) = session(&profile, seed);
    compose(&mut g, &mut rng, 1..=6);
    let boundary = g.force_session_variant_named_at("comping", "orgue", 5)?;
    let first = compose(&mut g, &mut rng, 7..=BARS);

    // Rejeu depuis la mesure 1 (le seek de l'hôte) : mêmes mesures avant la frontière, même
    // changement à la frontière.
    g.reset_to_initial();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let replay = compose(&mut g, &mut rng, 1..=BARS);
    let organ = program("orgue", &profile, "comping")?;
    for (index, snapshot) in replay.iter().enumerate() {
        let bar = index + 1;
        let expected = if bar < boundary {
            program(&named(&replay[0], "comping"), &profile, "comping")?
        } else {
            organ
        };
        assert_eq!(snapshot.instruments.and_then(|i| i.chords_program), expected, "mesure {bar}");
    }
    assert_eq!(
        jsons(&replay[6..]),
        jsons(&first),
        "le rejeu refait les mesures composées après la commande"
    );
    Ok(())
}

#[test]
fn les_groupes_qui_reglent_le_tempo_la_tonalite_ou_l_arc_sont_refuses_sans_rien_changer()
-> TestResult {
    let profile = fixture()?;
    let (mut reference, mut rng) = session(&profile, 5);
    let linear = compose(&mut reference, &mut rng, 1..=BARS);

    let (mut g, mut rng) = session(&profile, 5);
    let mut heard = compose(&mut g, &mut rng, 1..=14);
    for (group, name, what) in [
        ("tempo", "lent", "le tempo"),
        ("tonalite", "fa", "la tonalité"),
        ("arc", "orchestre", "l'arc"),
    ] {
        let error = g.force_session_variant_named_at(group, name, 11).err().ok_or(group)?;
        assert!(error.contains(what) && error.contains(group), "{error}");
    }
    assert!(g.forced_session_variants().is_empty(), "un refus n'impose rien");
    heard.extend(compose(&mut g, &mut rng, 15..=BARS));
    assert_eq!(jsons(&heard), jsons(&linear), "la séance est celle d'une séance sans commande");
    Ok(())
}

#[test]
fn les_refus_de_nom_de_groupe_de_profil_et_de_depart_laissent_la_session_intacte() -> TestResult {
    let profile = fixture()?;
    let (mut g, mut rng) = session(&profile, 5);
    // Avant la première mesure composée : rien n'est encore tiré.
    let early = g.force_session_variant_named_at("comping", "orgue", 1).err().ok_or("tôt")?;
    assert!(early.contains("aucune mesure composée"), "{early}");
    let early = g.redraw_session_variants_at(&[], 1).err().ok_or("tôt")?;
    assert!(early.contains("aucune mesure composée"), "{early}");
    compose(&mut g, &mut rng, 1..=2);

    let error = g.force_session_variant_named_at("comping", "tuba", 1).err().ok_or("nom")?;
    assert!(error.contains("tuba") && error.contains("piano"), "{error}");
    let error = g.force_session_variant_named_at("cuivres", "piano", 1).err().ok_or("groupe")?;
    assert!(error.contains("cuivres"), "{error}");
    let error = g.redraw_session_variants_at(&["cuivres".to_owned()], 1).err().ok_or("garde")?;
    assert!(error.contains("cuivres"), "{error}");
    // Tous les groupes gardés : rien à retirer.
    let all: Vec<String> =
        ["comping", "basse", "kit", "voicing", "registre", "energie"].map(str::to_owned).into();
    let error = g.redraw_session_variants_at(&all, 1).err().ok_or("rien")?;
    assert!(error.contains("aucun groupe à retirer"), "{error}");
    assert!(g.forced_session_variants().is_empty());

    // Un profil sans variantes refuse.
    let mut plain = fixture()?;
    plain.session.variants.clear();
    plain.session.arcs.clear();
    let (mut g, mut rng) = session(&plain, 5);
    compose(&mut g, &mut rng, 1..=2);
    let error = g.force_session_variant_named_at("comping", "piano", 1).err().ok_or("vide")?;
    assert!(error.contains("pas de variantes"), "{error}");
    let error = g.redraw_session_variants_at(&[], 1).err().ok_or("vide")?;
    assert!(error.contains("pas de variantes"), "{error}");
    Ok(())
}

#[test]
fn un_groupe_aux_presets_odin_n_est_pas_change_a_chaud() -> TestResult {
    let mut profile = fixture()?;
    for (name, preset) in [("a", "synth_a"), ("b", "synth_b")] {
        let spec = OdinTrackSpec {
            zones: vec![OdinZone {
                when: None,
                preset: preset.to_owned(),
                level_db: 0.0,
                glide_ms: 80.0,
                transpose: 0,
                morph: Vec::new(),
            }],
        };
        profile.session.variants.push(SessionVariant {
            group: "synth".to_owned(),
            name: name.to_owned(),
            odin: [(TrackId::Bass, spec)].into(),
            ..Default::default()
        });
    }
    let (mut g, mut rng) = session(&profile, 5);
    compose(&mut g, &mut rng, 1..=2);
    let error = g.force_session_variant_named_at("synth", "b", 1).err().ok_or("odin")?;
    assert!(error.contains("Odin"), "{error}");
    // Le tirage au hasard laisse ce groupe tel quel.
    let held = g.session().map(|s| s.forced_indices()).ok_or("tirage")?;
    g.redraw_session_variants_at(&[], 1)?;
    let after = g.session_at(BLUES + 1).map(|s| s.forced_indices()).ok_or("tirage")?;
    let synth = |forced: &[(String, usize)]| forced.iter().find(|(g, _)| g == "synth").cloned();
    assert_eq!(synth(&held), synth(&after));
    Ok(())
}

#[test]
fn un_nouveau_tirage_garde_les_groupes_listes_et_ceux_qui_reglent_le_temps() -> TestResult {
    let profile = fixture()?;
    let seed = plain_seed(&profile, "orgue")?;
    let (mut reference, mut rng) = session(&profile, seed);
    let linear = compose(&mut reference, &mut rng, 1..=BARS);

    let (mut g, mut rng) = session(&profile, seed);
    let mut heard = compose(&mut g, &mut rng, 1..=14);
    let keep = vec!["comping".to_owned(), "kit".to_owned()];
    let boundary = g.redraw_session_variants_at(&keep, 11)?;
    assert_eq!(boundary, BLUES + 1);
    heard.truncate(boundary - 1);
    heard.extend(compose(&mut g, &mut rng, boundary..=BARS));

    let mut redrawn = Vec::new();
    for (changed, original) in heard.iter().zip(&linear) {
        let bar = changed.index;
        // Tempo, tonalité, arc (et ce que l'hôte garde) : ceux de la séance, partout.
        assert_eq!(changed.tempo, original.tempo, "mesure {bar} : tempo");
        assert_eq!(changed.swing_ratio, original.swing_ratio, "mesure {bar} : swing du tempo");
        assert_eq!(changed.position, original.position, "mesure {bar} : position");
        for group in ["tempo", "tonalite", "arc", "comping", "kit"] {
            assert_eq!(named(changed, group), named(original, group), "mesure {bar} : {group}");
        }
        if bar < boundary {
            assert_eq!(
                json(changed),
                json(original),
                "mesure {bar} : d'avant la frontière, inchangée"
            );
        } else {
            redrawn.extend(
                ["basse", "voicing", "registre", "energie"]
                    .into_iter()
                    .filter(|group| named(changed, group) != named(original, group)),
            );
            // Chaque groupe retiré a une variante autre que celle de la séance.
            for group in ["basse", "voicing", "registre", "energie"] {
                assert_ne!(named(changed, group), named(original, group), "{group}");
            }
        }
    }
    assert!(!redrawn.is_empty());
    assert!(
        g.forced_session_variants().is_empty(),
        "un tirage au hasard n'est pas une variante imposée"
    );
    Ok(())
}

#[test]
fn un_nouveau_tirage_est_deterministe_et_change_a_chaque_commande() -> TestResult {
    let profile = fixture()?;
    let draw = |presses: usize| -> TestResult<Vec<Vec<(String, usize)>>> {
        let (mut g, mut rng) = session(&profile, 9);
        compose(&mut g, &mut rng, 1..=2);
        let mut seen = Vec::new();
        for _ in 0..presses {
            let boundary = g.redraw_session_variants_at(&[], 1)?;
            seen.push(g.session_at(boundary).map(|s| s.forced_indices()).ok_or("tirage")?);
        }
        Ok(seen)
    };
    let first = draw(3)?;
    assert_eq!(first, draw(3)?, "même séance, mêmes commandes : mêmes tirages");
    // Chaque pression remplace le tirage de la précédente à la même frontière, et change toutes
    // les variantes redessinables.
    let (mut g, mut rng) = session(&profile, 9);
    compose(&mut g, &mut rng, 1..=2);
    let initial = g.session().map(|s| s.forced_indices()).ok_or("tirage")?;
    let mut held = initial.clone();
    for _ in 0..3 {
        let boundary = g.redraw_session_variants_at(&[], 1)?;
        let now = g.session_at(boundary).map(|s| s.forced_indices()).ok_or("tirage")?;
        for ((group, before), (_, after)) in held.iter().zip(&now) {
            let pinned = ["tempo", "tonalite", "arc"].contains(&group.as_str());
            assert_eq!(before != after, !pinned, "groupe {group}");
        }
        held = now;
    }
    Ok(())
}

#[test]
fn deux_changements_a_la_meme_frontiere_se_cumulent() -> TestResult {
    let profile = fixture()?;
    let seed = plain_seed(&profile, "orgue")?;
    let (mut g, mut rng) = session(&profile, seed);
    let before = compose(&mut g, &mut rng, 1..=4);
    let current = before[0].instruments.ok_or("programmes")?;
    let bass = if named(&before[0], "basse") == "contrebasse" {
        "basse_electrique"
    } else {
        "contrebasse"
    };
    let bass_program = program(bass, &profile, "basse")?;
    assert_ne!(current.bass_program, bass_program);
    let a = g.force_session_variant_named_at("comping", "orgue", 3)?;
    let b = g.force_session_variant_named_at("basse", bass, 3)?;
    assert_eq!(a, b);
    let after = compose(&mut g, &mut rng, 5..=a);
    let after = &after[after.len() - 1..];
    let instruments = after[0].instruments.ok_or("programmes")?;
    assert_eq!(instruments.chords_program, program("orgue", &profile, "comping")?);
    assert_eq!(instruments.bass_program, bass_program);
    assert_eq!(named(&after[0], "comping"), "orgue");
    assert_eq!(named(&after[0], "basse"), bass);
    Ok(())
}

#[test]
fn le_choix_a_chaud_reste_impose_a_la_graine_suivante_pas_le_tirage() -> TestResult {
    let profile = fixture()?;
    let seed = plain_seed(&profile, "orgue")?;
    let (mut g, mut rng) = session(&profile, seed);
    compose(&mut g, &mut rng, 1..=4);
    g.force_session_variant_named_at("comping", "orgue", 3)?;
    g.redraw_session_variants_at(&["comping".to_owned()], 3)?;
    let imposed = g.forced_session_variants();
    assert_eq!(imposed.len(), 1, "seul le choix nommé est imposé : {imposed:?}");

    // Nouvelle graine, depuis la mesure 1 (ce que fait l'hôte) : le choix tient, sans changement
    // à chaud à rejouer.
    g.forget_session_changes();
    g.reset_to_initial();
    let mut rng = ChaCha8Rng::seed_from_u64(seed + 1000);
    let flow = compose(&mut g, &mut rng, 1..=BARS);
    assert!(flow.iter().all(|s| named(s, "comping") == "orgue"));
    Ok(())
}
