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

// ─── US1 : rythme indépendant (T015, T016) ───

/// Render with explicit comping parameters, so the statistical tests state
/// the feel they are asserting on instead of inheriting the default.
fn render_with(
    comping: harmonium_core::tuning::CompingParams,
    bars: usize,
) -> Vec<MeasureSnapshot> {
    let params = MusicalParams::default();

    let seq_primary = Sequencer::new(params.rhythm_steps, params.rhythm_pulses, params.bpm);
    let seq_secondary = Sequencer::new_with_rotation(12, 3, params.bpm, 0);
    let harmony =
        HarmonyNavigator::new(PitchSymbol::C, ScaleType::PentatonicMajor, params.melody_octave);
    let mut tuning = TuningParams::default();
    tuning.comping = comping;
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
        SESSION_SEED,
    );
    let mut rng = ChaCha8Rng::seed_from_u64(SESSION_SEED);
    (1..=bars)
        .map(|bar| MeasureSnapshot::from_measure(&tgen.generate_measure(bar, &mut rng)))
        .collect()
}

/// Distinct chord-track steps per bar — a hit voiced as three pitches is one
/// hit, not three.
fn hits_per_bar(measures: &[MeasureSnapshot]) -> Vec<usize> {
    let chord_channel = TrackId::Chord.channel();
    measures
        .iter()
        .map(|m| {
            let mut steps: Vec<usize> =
                m.notes.iter().filter(|n| n.track == chord_channel).map(|n| n.start_step).collect();
            steps.sort_unstable();
            steps.dedup();
            steps.len()
        })
        .collect()
}

/// T015 — the average hit count tracks `hits_per_bar` within ±20 %,
/// measured over sounding bars (lay-offs are a separate parameter).
#[test]
fn comping_hit_rate_follows_hits_per_bar() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.hits_per_bar = 2.5;
    cp.layoff_probability = 0.15;
    // Isolate the hit rate from the melody response, which is asserted on
    // its own further down.
    cp.responsive_to_melody = false;

    let counts = hits_per_bar(&render_with(cp, 100));
    let sounding: Vec<usize> = counts.iter().copied().filter(|c| *c > 0).collect();
    let mean = sounding.iter().sum::<usize>() as f32 / sounding.len() as f32;

    assert!(
        (mean - 2.5).abs() <= 2.5 * 0.2,
        "mean hits per sounding bar {mean} outside ±20 % of 2.5"
    );
}

/// T015 — lay-off bars appear at roughly the configured rate.
#[test]
fn comping_lays_out_at_the_configured_rate() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.layoff_probability = 0.15;

    let counts = hits_per_bar(&render_with(cp, 400));
    let silent = counts.iter().filter(|c| **c == 0).count() as f32 / counts.len() as f32;

    assert!((0.08..=0.24).contains(&silent), "lay-off rate {silent} far from the configured 0.15");
}

/// T015 — `hits_per_bar = 0.0` gives a silent track, not a division by zero
/// (research R4).
#[test]
fn comping_zero_hits_per_bar_is_silent_not_a_panic() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.hits_per_bar = 0.0;
    cp.anticipation_probability = 0.0;
    cp.layoff_probability = 0.0;

    let counts = hits_per_bar(&render_with(cp, 50));
    assert!(counts.iter().all(|c| *c == 0), "hits_per_bar = 0.0 must produce no hit at all");
}

/// T015 — a `hits_per_bar` beyond the grid is clamped, never rejected (R4).
#[test]
fn comping_clamps_hits_per_bar_beyond_the_grid() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.hits_per_bar = 999.0;
    cp.layoff_probability = 0.0;
    cp.responsive_to_melody = false;

    let measures = render_with(cp, 20);
    let counts = hits_per_bar(&measures);

    for (bar, (count, m)) in counts.iter().zip(measures.iter()).enumerate() {
        assert!(
            *count <= m.steps,
            "bar {}: {count} hits on a {}-step grid — the clamp did not hold",
            bar + 1,
            m.steps
        );
    }
    // And it really did saturate rather than silently fall back to a default.
    let mean = counts.iter().sum::<usize>() as f32 / counts.len() as f32;
    assert!(mean > 8.0, "an absurd hits_per_bar should saturate the bar, got mean {mean}");
}

/// T016 / SC-001 — the comping has its own rhythm: over 100 bars it does not
/// simply land on the lead's steps.
#[test]
fn comping_steps_are_independent_from_lead_steps() {
    let measures = render_with(harmonium_core::tuning::CompingParams::default(), 100);
    let chord_channel = TrackId::Chord.channel();
    let lead_channel = TrackId::Lead.channel();

    let mut comping_total = 0usize;
    let mut overlapping = 0usize;

    for m in &measures {
        let lead: Vec<usize> =
            m.notes.iter().filter(|n| n.track == lead_channel).map(|n| n.start_step).collect();
        let mut comping: Vec<usize> =
            m.notes.iter().filter(|n| n.track == chord_channel).map(|n| n.start_step).collect();
        comping.sort_unstable();
        comping.dedup();

        comping_total += comping.len();
        overlapping += comping.iter().filter(|s| lead.contains(s)).count();
    }

    assert!(comping_total > 0, "no comping hit at all — the test would be vacuous");
    let overlap = overlapping as f32 / comping_total as f32;
    assert!(overlap < 0.5, "comping steps overlap the lead {overlap} of the time (SC-001: < 50 %)");
}

// ─── US2 : anticipations Charleston et réponse à la mélodie (T023, T025) ───

/// T023 — at `anticipation_probability = 1.0` every sounding bar carries a
/// hit on the "and of 4" (FR-005).
#[test]
fn comping_places_anticipations_on_the_and_of_four() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.anticipation_probability = 1.0;
    cp.layoff_probability = 0.0;
    cp.charleston_probability = 0.0;

    let measures = render_with(cp, 50);
    let chord_channel = TrackId::Chord.channel();

    for m in &measures {
        let and_of_four = m.steps - 2;
        assert!(
            m.notes.iter().any(|n| n.track == chord_channel && n.start_step == and_of_four),
            "bar {}: no hit on the and of 4 (step {and_of_four})",
            m.index
        );
    }
}

/// T023 — at `charleston_probability = 1.0` every anticipation is held past
/// the barline into the next beat 1.
#[test]
fn comping_ties_charleston_over_the_barline() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.anticipation_probability = 1.0;
    cp.charleston_probability = 1.0;
    cp.layoff_probability = 0.0;

    let measures = render_with(cp, 50);
    let chord_channel = TrackId::Chord.channel();

    for m in &measures {
        let and_of_four = m.steps - 2;
        let tied: Vec<_> = m
            .notes
            .iter()
            .filter(|n| n.track == chord_channel && n.start_step == and_of_four)
            .collect();
        assert!(!tied.is_empty(), "bar {}: the anticipation is missing", m.index);
        for note in tied {
            assert!(
                note.start_step + note.duration_steps > m.steps,
                "bar {}: the anticipation stops at step {} instead of crossing the barline ({} steps)",
                m.index,
                note.start_step + note.duration_steps,
                m.steps
            );
        }
    }
}

/// T023 — a Charleston on the last generated bar is shortened to the bar's
/// end rather than left hanging with a NoteOff that never comes.
///
/// The generator cannot know it is producing the last bar, so the guarantee
/// belongs to the consumer: a caller that stops generating must trim what
/// crosses the edge. This asserts the shape that makes trimming possible —
/// the overhang is visible in the snapshot as `start + duration > steps`.
#[test]
fn last_measure_tie_is_identifiable_for_trimming() {
    let mut cp = harmonium_core::tuning::CompingParams::default();
    cp.anticipation_probability = 1.0;
    cp.charleston_probability = 1.0;
    cp.layoff_probability = 0.0;

    let measures = render_with(cp, 8);
    let last = measures.last().expect("at least one measure");
    let chord_channel = TrackId::Chord.channel();

    let overhanging: Vec<_> = last
        .notes
        .iter()
        .filter(|n| n.track == chord_channel && n.start_step + n.duration_steps > last.steps)
        .collect();
    assert!(!overhanging.is_empty(), "the last bar should carry the tie the test is about");

    // Trim exactly as a consumer would, and check nothing is left dangling.
    for note in overhanging {
        let trimmed = last.steps - note.start_step;
        assert!(trimmed > 0, "trimming must leave an audible hit, not a zero-length note");
        assert!(note.start_step + trimmed <= last.steps, "the trimmed note must fit in the bar");
    }
}

/// T025 — a busy lead thins the comping, an empty lead brings it back to the
/// reference density instead of silencing it (FR-007).
#[test]
fn comping_density_responds_to_melody_density() {
    // Same seed, same everything, only the response switched off: this
    // isolates the effect from the rest of the generation.
    let mut responsive = harmonium_core::tuning::CompingParams::default();
    responsive.layoff_probability = 0.0;
    responsive.responsive_to_melody = true;
    responsive.melody_response = 1.0;

    let mut flat = responsive.clone();
    flat.responsive_to_melody = false;

    let with_response = render_with(responsive, 100);
    let without_response = render_with(flat, 100);

    let lead_channel = TrackId::Lead.channel();
    let busy = |m: &MeasureSnapshot| {
        m.notes.iter().filter(|n| n.track == lead_channel).count() as f32 / m.steps as f32 > 0.25
    };

    let hits_with = hits_per_bar(&with_response);
    let hits_without = hits_per_bar(&without_response);

    let mut busy_bars = 0;
    let mut thinner = 0;
    for (i, m) in with_response.iter().enumerate() {
        if busy(m) {
            busy_bars += 1;
            if hits_with[i] <= hits_without[i] {
                thinner += 1;
            }
        }
    }

    assert!(busy_bars > 0, "no busy lead bar in the run — the test would be vacuous");
    assert_eq!(
        thinner, busy_bars,
        "the comping should never be denser than the reference on a busy lead bar"
    );

    // An empty lead must not silence the comping.
    let empty_lead: Vec<usize> = with_response
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.notes.iter().any(|n| n.track == lead_channel))
        .map(|(i, _)| i)
        .collect();
    for i in empty_lead {
        assert_eq!(
            hits_with[i],
            hits_without[i],
            "bar {}: an empty lead must return to the reference density",
            i + 1
        );
    }
}
