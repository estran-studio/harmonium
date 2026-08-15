//! Comping voice — the non-regression invariant and its determinism.
//!
//! These assert on the `MeasureSnapshot` stream, never on internal comping
//! structures (repo constitution II). The snapshot is the engine's only
//! commitment to the outside world, so it is the only thing worth locking.

use harmonium_core::{
    harmony::{driver::HarmonicDriver, melody::HarmonyNavigator},
    params::{CurrentState, MusicalParams},
    report::{MeasureSnapshot, NoteSnapshot},
    sequencer::Sequencer,
    timeline::{TimelineGenerator, TrackId},
    tuning::TuningParams,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rust_music_theory::{note::PitchSymbol, scale::ScaleType};

const SESSION_SEED: u64 = 0xC0FF_EE42;
const BARS: usize = 100;

/// Render `BARS` measures and return them as snapshots — the same conversion
/// the host performs before handing measures to the outside world.
fn render(enable_voicing: bool, session_seed: u64) -> Vec<MeasureSnapshot> {
    let mut params = MusicalParams::default();
    params.enable_voicing = enable_voicing;

    let seq_primary = Sequencer::new(params.rhythm_steps, params.rhythm_pulses, params.bpm);
    let seq_secondary = Sequencer::new_with_rotation(12, 3, params.bpm, 0);
    let harmony =
        HarmonyNavigator::new(PitchSymbol::C, ScaleType::PentatonicMajor, params.melody_octave);
    let tuning = TuningParams::default();
    let driver = HarmonicDriver::new(params.key_root, &tuning.harmony_driver);

    let state = CurrentState {
        bpm: params.bpm,
        density: params.rhythm_density,
        tension: params.harmony_tension,
        smoothness: params.melody_smoothness,
        valence: params.harmony_valence,
        arousal: 0.5,
    };

    let mut tgen = TimelineGenerator::new(
        seq_primary,
        seq_secondary,
        harmony,
        Some(driver),
        params,
        state,
        tuning,
        session_seed,
    );

    // The main stream is seeded exactly as the host seeds it at session start.
    let mut rng = ChaCha8Rng::seed_from_u64(session_seed);

    (1..=BARS)
        .map(|bar| MeasureSnapshot::from_measure(&tgen.generate_measure(bar, &mut rng)))
        .collect()
}

/// Notes of every track except the chord track, in snapshot order.
fn notes_except_chords(measures: &[MeasureSnapshot]) -> Vec<Vec<NoteSnapshot>> {
    let chord_channel = TrackId::Chord.channel();
    measures
        .iter()
        .map(|m| m.notes.iter().filter(|n| n.track != chord_channel).cloned().collect())
        .collect()
}

fn chord_notes(measures: &[MeasureSnapshot]) -> Vec<Vec<NoteSnapshot>> {
    let chord_channel = TrackId::Chord.channel();
    measures
        .iter()
        .map(|m| m.notes.iter().filter(|n| n.track == chord_channel).cloned().collect())
        .collect()
}

/// T010 — the invariant that matters more than any other (research R5).
///
/// If it falls, the comping is drawing from the main stream and every saved
/// session replays differently the moment the chord voice is switched on.
#[test]
fn comping_does_not_perturb_existing_tracks() {
    let without = render(false, SESSION_SEED);
    let with = render(true, SESSION_SEED);

    assert_eq!(without.len(), BARS);
    assert_eq!(with.len(), BARS);

    // No chord notes at all when the voice is off — otherwise the comparison
    // below would be comparing the wrong thing.
    assert!(
        chord_notes(&without).iter().all(Vec::is_empty),
        "voicing disabled must produce no chord-track note"
    );

    let baseline = notes_except_chords(&without);
    let active = notes_except_chords(&with);

    for (bar, (before, after)) in baseline.iter().zip(active.iter()).enumerate() {
        assert_eq!(
            before,
            after,
            "bar {} — bass/lead/snare/hat changed when the comping was enabled",
            bar + 1
        );
    }

    // The chord context itself must be untouched too: same progression, same
    // bar-by-bar chord names.
    for (before, after) in without.iter().zip(with.iter()) {
        assert_eq!(before.chord_name, after.chord_name);
        assert_eq!(before.chord_root_offset, after.chord_root_offset);
        assert_eq!(before.chord_is_minor, after.chord_is_minor);
    }
}

/// T011 — the comping is itself reproducible (FR-010): two renders at
/// identical seed produce identical chord-track notes in the snapshot.
#[test]
fn comping_is_deterministic_at_identical_seed() {
    let first = chord_notes(&render(true, SESSION_SEED));
    let second = chord_notes(&render(true, SESSION_SEED));

    assert_eq!(first, second, "identical seed must replay identical chord-track notes");
    assert!(
        first.iter().any(|bar| !bar.is_empty()),
        "the comping must produce notes — an empty run would make this test vacuous"
    );
}

/// The child stream really is derived per session: a different session seed
/// gives a different comping, otherwise the derivation is ignoring its input.
#[test]
fn comping_differs_across_session_seeds() {
    let a = chord_notes(&render(true, SESSION_SEED));
    let b = chord_notes(&render(true, SESSION_SEED ^ 0xFFFF));

    assert_ne!(a, b, "a different session seed must produce a different comping");
}
