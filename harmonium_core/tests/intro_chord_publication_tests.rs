//! E16 : une mesure d'intro ou de clôture qui joue des notes de la piste `Chords` publie l'accord
//! réellement joué (qualité, notes de l'accord, gammes si le profil les demande), comme une mesure
//! de forme ; sans note d'accord, elle garde le contexte de la seule tonique.
use harmonium_core::{
    StyleProfile, TuningParams, compose::TuneGenerator, params::MusicalParams,
    report::MeasureSnapshot, timeline::TrackId,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SEEDS: std::ops::RangeInclusive<u64> = 1..=5;
/// Assez de mesures pour l'intro, les tours et la clôture du premier air de chaque profil.
const BARS: usize = 400;

fn stream(profile: &StyleProfile, seed: u64) -> TestResult<Vec<MeasureSnapshot>> {
    profile.validate()?;
    let mut params = MusicalParams::default();
    params.bpm = profile.meter.default_bpm;
    // La clôture du premier air : sa dernière mesure est jouée à la tonique.
    params.end_after_tour = true;
    let mut generator = TuneGenerator::new(params, TuningParams { profile: profile.clone() });
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Ok((1..=BARS)
        .map(|bar| MeasureSnapshot::from_measure(&generator.generate_measure(bar, &mut rng)))
        .collect())
}

fn chord_pitch_classes(snapshot: &MeasureSnapshot) -> Vec<u8> {
    let mut played: Vec<u8> = snapshot
        .notes
        .iter()
        .filter(|note| note.track == TrackId::Chords.channel())
        .map(|note| note.pitch % 12)
        .collect();
    played.sort_unstable();
    played.dedup();
    played
}

#[test]
fn une_mesure_qui_joue_des_accords_publie_l_accord_joue_pour_tous_les_profils() -> TestResult {
    let (mut intro_with_chords, mut outro_with_chords) = (0, 0);
    for profile in StyleProfile::distributed() {
        let id = &profile.meta.id;
        for seed in SEEDS {
            let snapshots = stream(profile, seed)?;
            let last_played = snapshots.iter().rposition(|s| !s.notes.is_empty());
            for (index, snapshot) in snapshots.iter().enumerate() {
                let played = chord_pitch_classes(snapshot);
                if played.is_empty() {
                    continue;
                }
                let context = format!("{id} graine {seed} mesure {}", snapshot.index);
                assert!(
                    !snapshot.chord_pitch_classes.is_empty(),
                    "{context} : notes de l'accord absentes"
                );
                let position = snapshot.position.ok_or("position absente")?;
                let outro = Some(index) == last_played;
                // Une mesure de forme peut enchaîner plusieurs accords (seul le premier est publié
                // à plat) ou tenir une pédale sans qualité typée : qualité et sous-ensemble se
                // vérifient là où la mesure joue un seul accord, l'intro et la clôture.
                if position.is_intro() || outro {
                    assert!(snapshot.chord_quality.is_some(), "{context} : qualité absente");
                    assert!(
                        played.iter().all(|pc| snapshot.chord_pitch_classes.contains(pc)),
                        "{context} : notes jouées {played:?} hors de l'accord publié {:?} ({})",
                        snapshot.chord_pitch_classes,
                        snapshot.chord_name
                    );
                    assert_eq!(
                        snapshot.scale_guidance.is_some(),
                        profile.harmony.scale_guidance,
                        "{context} : gammes publiées selon le profil"
                    );
                }
                intro_with_chords += usize::from(position.is_intro());
                outro_with_chords += usize::from(outro);
            }
        }
    }
    // Garde contre un test vide : des intros et des clôtures jouent bien des accords.
    assert!(intro_with_chords > 0, "aucune intro avec accords");
    assert!(outro_with_chords > 0, "aucune clôture avec accords");
    Ok(())
}

#[test]
fn une_mesure_d_intro_sans_accord_joue_garde_le_contexte_de_la_tonique() -> TestResult {
    let mut checked = 0;
    for profile in StyleProfile::distributed() {
        for seed in SEEDS {
            for snapshot in stream(profile, seed)? {
                let position = snapshot.position.ok_or("position absente")?;
                if !position.is_intro() || !chord_pitch_classes(&snapshot).is_empty() {
                    continue;
                }
                let context =
                    format!("{} graine {seed} mesure {}", profile.meta.id, snapshot.index);
                assert!(snapshot.chord_quality.is_none(), "{context}");
                assert!(snapshot.chord_pitch_classes.is_empty(), "{context}");
                assert!(snapshot.scale_guidance.is_none(), "{context}");
                assert_eq!(snapshot.chord_root_pc, position.key % 12, "{context}");
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "aucune intro sans accord");
    Ok(())
}
