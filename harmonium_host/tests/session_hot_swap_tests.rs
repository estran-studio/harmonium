//! E19 côté hôte : un changement de variante d'habillage à chaud recompose à partir de la
//! frontière de chorus, jette ce qui a été posté au-delà (nouvelle époque, `DropFrom`), laisse la
//! tête de lecture, la graine et les mesures d'avant telles quelles, et ne rejoue pas la séance.
//!
//! Même fixture et même montage que `session_orchestration_tests` : un compositeur sans flux
//! audio, dont le transport est un atome que le test déplace.
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use harmonium::{
    composer::MusicComposer,
    playback::{MEASURE_RING_CAP, RETURN_RING_CAP, TaggedMeasure, pack},
};
use harmonium_core::{StyleProfile, report::MeasureSnapshot};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SAMPLE_RATE: f64 = 44100.0;
const BLUES: usize = 12;
const BARS: usize = 36;

struct Rig {
    composer: MusicComposer,
    transport: Arc<AtomicU64>,
    staged: rtrb::Consumer<TaggedMeasure>,
}

fn rig(seed: u64) -> TestResult<Rig> {
    let profile = StyleProfile::load(format!(
        "{}/../tests/fixtures/profiles/grille_habillage",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    let (measure_tx, staged) = rtrb::RingBuffer::<TaggedMeasure>::new(MEASURE_RING_CAP);
    let (_return_tx, return_rx) = rtrb::RingBuffer::<TaggedMeasure>::new(RETURN_RING_CAP);
    let transport = Arc::new(AtomicU64::new(pack(1, 0)));
    let mut composer = MusicComposer::new_with_seed(
        SAMPLE_RATE,
        measure_tx,
        return_rx,
        Arc::clone(&transport),
        seed,
    );
    composer.set_profile(profile)?;
    composer.set_writehead_lookahead(BARS);
    Ok(Rig { composer, transport, staged })
}

fn named(s: &MeasureSnapshot, group: &str) -> String {
    s.session.iter().find(|v| v.group == group).map(|v| v.name.clone()).unwrap_or_default()
}

/// Mesure `bar` de la ligne du temps, en JSON (`MeasureSnapshot` n'implémente pas `PartialEq`).
fn timeline_json(composer: &MusicComposer, bar: usize) -> Option<String> {
    composer
        .timeline_measure(bar)
        .map(|m| serde_json::to_string(&MeasureSnapshot::from_measure(m)).unwrap_or_default())
}

fn chords_program(s: &MeasureSnapshot) -> Option<u8> {
    s.instruments.and_then(|i| i.chords_program)
}

/// Graine dont le comping n'est pas l'orgue et dont l'arc ne change pas de programme.
fn plain_seed() -> TestResult<u64> {
    for seed in 1..=128 {
        let mut rig = rig(seed)?;
        rig.composer.generate_bars(1);
        let first = rig.composer.take_snapshots();
        if named(&first[0], "arc") == "exposition" && named(&first[0], "comping") != "orgue" {
            return Ok(seed);
        }
    }
    Err("aucune graine à l'arc de profil parmi 128".into())
}

#[test]
fn le_changement_a_chaud_recompose_depuis_la_frontiere_sans_rejouer_la_seance() -> TestResult {
    let seed = plain_seed()?;
    let mut rig = rig(seed)?;
    rig.transport.store(pack(11, 0), Ordering::Relaxed);
    rig.composer.generate_ahead();
    let composed = rig.composer.take_snapshots();
    let last = composed.len();
    assert!(last > 3 * BLUES, "toute l'anticipation est composée : {last} mesures");
    // L'hôte a transmis les évictions de la mise en route (`publish`).
    let _ = rig.composer.take_pending_drop();
    // Le callback audio a dépilé ce qui était posté : la file est vide pour la suite.
    while rig.staged.pop().is_ok() {}
    let before = chords_program(&composed[0]);
    let epoch = rig.composer.epoch();
    let heard = timeline_json(&rig.composer, 12);

    let boundary = rig.composer.force_session_variant_named_at_boundary("comping", "orgue")?;
    assert_eq!(boundary, BLUES + 1, "le chorus 2 ouvre à la mesure 13");
    assert_eq!(rig.composer.session_seed(), seed, "même graine");
    assert_eq!(rig.composer.playhead_bar(), 11, "la tête de lecture n'a pas bougé");
    assert_eq!(rig.composer.writehead_position(), boundary, "recomposition depuis la frontière");
    assert!(rig.composer.epoch() > epoch, "les boîtes postées plus loin sont périmées");
    assert_eq!(
        rig.composer.take_pending_drop(),
        Some((boundary, rig.composer.epoch())),
        "l'audio jette à partir de la frontière, pas depuis la mesure 1"
    );
    assert_eq!(
        timeline_json(&rig.composer, 12),
        heard,
        "la mesure d'avant la frontière est celle qui sonne"
    );
    assert!(rig.composer.timeline_measure(boundary).is_none(), "à recomposer");

    rig.composer.generate_ahead();
    let recomposed = rig.composer.take_snapshots();
    assert_eq!(recomposed.first().map(|s| s.index), Some(boundary), "aucune mesure d'avant");
    assert_eq!(recomposed.last().map(|s| s.index), Some(last));
    let organ = recomposed.iter().find_map(chords_program);
    assert_ne!(organ, before);
    for snapshot in &recomposed {
        assert_eq!(chords_program(snapshot), organ, "mesure {}", snapshot.index);
        assert_eq!(named(snapshot, "comping"), "orgue");
        let original = &composed[snapshot.index - 1];
        assert_eq!(snapshot.tempo, original.tempo);
        assert_eq!(
            serde_json::to_string(&snapshot.notes)?,
            serde_json::to_string(&original.notes)?,
            "mesure {} : mêmes notes",
            snapshot.index
        );
        assert_eq!(snapshot.chord_name, original.chord_name);
    }
    assert_eq!(
        rig.composer.session_variants().iter().find(|v| v.group == "comping").map(|v| &*v.name),
        Some("orgue")
    );

    // Les boîtes postées après la commande portent la nouvelle époque : celles de la frontière et
    // d'après jouent l'orgue ; les mesures d'avant (reposées à l'identique, sans recomposition)
    // gardent leur programme.
    let mut after = Vec::new();
    while let Ok(staged) = rig.staged.pop() {
        if staged.epoch == rig.composer.epoch() {
            let program = staged.measure.instruments.and_then(|i| i.chords_program);
            let expected = if staged.measure.index < boundary { before } else { organ };
            assert_eq!(program, expected, "boîte de la mesure {}", staged.measure.index);
            after.push(staged.measure.index);
        }
    }
    assert!(after.contains(&boundary), "la frontière est reposée : {after:?}");

    // Le seek rejoue le changement à la même mesure.
    rig.composer.deterministic_seek(1);
    rig.composer.generate_ahead();
    let replay = rig.composer.take_snapshots();
    assert_eq!(replay.len(), last);
    for snapshot in &replay {
        let expected = if snapshot.index < boundary { before } else { organ };
        assert_eq!(chords_program(snapshot), expected, "mesure {}", snapshot.index);
    }
    Ok(())
}

#[test]
fn un_refus_ne_touche_ni_la_ligne_du_temps_ni_l_epoque() -> TestResult {
    let seed = plain_seed()?;
    let mut rig = rig(seed)?;
    rig.transport.store(pack(5, 0), Ordering::Relaxed);
    rig.composer.generate_ahead();
    let _ = rig.composer.take_snapshots();
    let _ = rig.composer.take_pending_drop();
    let (epoch, writehead) = (rig.composer.epoch(), rig.composer.writehead_position());

    let tempo = rig.composer.force_session_variant_named_at_boundary("tempo", "lent");
    assert!(tempo.err().is_some_and(|e| e.contains("le tempo")));
    let unknown = rig.composer.force_session_variant_named_at_boundary("comping", "tuba");
    assert!(unknown.is_err());
    let keep = rig.composer.redraw_session_variants(&["cuivres".to_owned()]);
    assert!(keep.is_err());

    assert_eq!(rig.composer.epoch(), epoch);
    assert_eq!(rig.composer.writehead_position(), writehead);
    assert_eq!(rig.composer.take_pending_drop(), None);
    Ok(())
}

#[test]
fn un_nouveau_tirage_ne_touche_ni_le_tempo_ni_la_tonalite_et_garde_les_groupes_listes() -> TestResult
{
    let seed = plain_seed()?;
    let mut rig = rig(seed)?;
    rig.transport.store(pack(2, 0), Ordering::Relaxed);
    rig.composer.generate_ahead();
    let composed = rig.composer.take_snapshots();

    let boundary = rig.composer.redraw_session_variants(&["comping".to_owned()])?;
    assert_eq!(boundary, BLUES + 1);
    rig.composer.generate_ahead();
    let recomposed = rig.composer.take_snapshots();
    assert_eq!(recomposed.first().map(|s| s.index), Some(boundary));
    for snapshot in &recomposed {
        let original = &composed[snapshot.index - 1];
        assert_eq!(snapshot.tempo, original.tempo);
        assert_eq!(snapshot.composition_bpm, original.composition_bpm);
        assert_eq!(snapshot.position, original.position);
        assert_eq!(snapshot.chord_name, original.chord_name);
        for group in ["tempo", "tonalite", "arc", "comping"] {
            assert_eq!(named(snapshot, group), named(original, group), "{group}");
        }
        for group in ["basse", "kit", "voicing", "registre", "energie"] {
            assert_ne!(named(snapshot, group), named(original, group), "{group}");
        }
    }
    Ok(())
}

#[test]
fn une_nouvelle_graine_garde_le_choix_a_chaud_mais_oublie_le_tirage() -> TestResult {
    let seed = plain_seed()?;
    let mut rig = rig(seed)?;
    rig.transport.store(pack(2, 0), Ordering::Relaxed);
    rig.composer.generate_ahead();
    let _ = rig.composer.take_snapshots();
    rig.composer.force_session_variant_named_at_boundary("comping", "orgue")?;
    rig.composer.redraw_session_variants(&["comping".to_owned()])?;

    rig.composer.set_seed(seed + 1);
    rig.transport.store(pack(1, 0), Ordering::Relaxed);
    rig.composer.generate_ahead();
    let restarted = rig.composer.take_snapshots();
    assert_eq!(restarted[0].index, 1, "une nouvelle graine repart de la mesure 1");
    assert!(
        restarted.iter().all(|s| named(s, "comping") == "orgue"),
        "le choix nommé reste imposé, sur toute la séance"
    );
    // Les autres groupes sont ceux de la nouvelle graine, pas du tirage au hasard de l'ancienne.
    let mut fresh = self::rig(seed + 1)?;
    fresh.composer.force_session_variant_named("comping", "orgue")?;
    fresh.composer.generate_ahead();
    let fresh = fresh.composer.take_snapshots();
    assert_eq!(
        restarted.iter().map(|s| s.session.clone()).collect::<Vec<_>>(),
        fresh.iter().map(|s| s.session.clone()).collect::<Vec<_>>()
    );
    Ok(())
}
