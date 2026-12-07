//! E18 : Énergie (`SetIntensity`) et Batterie (`SetPercussionDensity`) sur les 32 profils distribués.
//!
//! Contrat publié aux hôtes :
//! - monter l'énergie ne baisse la vélocité d'aucune piste (accords, basse, batterie) ;
//! - un changement de cran de batterie qui change le rendu s'entend dans les deux mesures qui suivent
//!   celle sous la tête (la lookahead de l'application compose déjà quatre mesures en avance) ;
//! - sur les quatre profils sans percussion, la commande ne change rien.
//!
//! Mesuré sur le flux de `MeasureSnapshot` d'un hôte hors ligne (8 kHz, sans périphérique),
//! accompagnement seul (`EnableMelody(false)`), toutes les pistes entrées dès la mesure 1, cinq graines.

// Les préparations fallibles sont des assertions de test, jamais du code temps réel.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

use harmonium::{LiveHost, playback::PlaybackEngine};
use harmonium_core::{
    EngineCommand, MeasureSnapshot, StyleProfile,
    compose::{EntryPoint, Part},
};

const SAMPLE_RATE: f64 = 8000.0;
const SEEDS: [u64; 5] = [1, 7, 42, 2024, 31415];
/// Mesures jouées pour mesurer la vélocité.
const BARS: usize = 8;
/// Crans de l'interface d'Énergie.
const LEVELS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
/// Mesure sous la tête quand la commande part ; les mesures suivantes sont déjà composées en avance
/// (lookahead par défaut de l'application : 4 mesures).
const COMMAND_BAR: usize = 3;
/// Mesures observées après la commande.
const AFTER_BARS: usize = 6;
/// Plafond publié du délai de Batterie : mesures entre celle sous la tête et la première qui change.
const MAX_PERCUSSION_DELAY: usize = 2;
/// Tolérance sur la vélocité moyenne par attaque d'une piste entre deux crans voisins (unités MIDI,
/// moyenne des graines) : une attaque de plus ou de moins déplace la moyenne sans que le jeu soit plus doux.
const VELOCITY_TOLERANCE: f64 = 1.0;
/// Pistes publiées : accords, basse, batterie (les deux voies de percussion ensemble).
const TRACKS: [&str; 3] = ["accords", "basse", "batterie"];
const CHORDS: usize = 0;
const BASS: usize = 1;
const DRUMS: usize = 2;
/// Profils sans percussion : Batterie ne change rien (l'interface masque le cadran).
const WITHOUT_PERCUSSION: [&str; 4] = [
    "gigue_britannique_coloniale",
    "hornpipe_britannique_coloniale",
    "reel_britannique_coloniale",
    "valse_britannique_coloniale",
];

fn group(track: u8) -> Option<usize> {
    match track {
        1 => Some(CHORDS),
        2 => Some(BASS),
        3 | 4 => Some(DRUMS),
        _ => None,
    }
}

/// Fait entrer toutes les pistes dès la mesure 1 : l'impro sans mélodie sur une grille les joue ainsi
/// (les styles traditionnels attendent sinon la deuxième passe de l'air).
fn from_start(mut profile: StyleProfile) -> StyleProfile {
    let start = EntryPoint::from_start(Part(0));
    let e = &mut profile.arrangement.entries;
    for entry in
        [&mut e.melody, &mut e.chords, &mut e.bass, &mut e.countermelody].into_iter().flatten()
    {
        *entry = start;
    }
    e.percussion_low = start;
    e.percussion_high = start;
    profile
}

fn host() -> (LiveHost, PlaybackEngine) {
    LiveHost::detached(None, None, &[], SAMPLE_RATE).unwrap()
}

/// Ordre de démarrage d'une impro d'accompagnement : profil, tempo, swing, mélodie éteinte.
fn configure(host: &mut LiveHost, profile: &StyleProfile) {
    host.apply(EngineCommand::SetStyleProfile(Box::new(profile.clone()))).unwrap();
    host.apply(EngineCommand::SetBpm(profile.meter.default_bpm)).unwrap();
    host.apply(EngineCommand::SetSwing(profile.meter.default_swing_ratio)).unwrap();
    host.apply(EngineCommand::EnableMelody(false)).unwrap();
}

fn begin(host: &mut LiveHost, seed: u64) {
    host.apply(EngineCommand::SetSeed(seed)).unwrap();
    host.apply(EngineCommand::Seek(1)).unwrap();
}

/// Fait avancer la lecture hors ligne jusqu'à ce que `done` soit vrai ; garde la dernière version
/// publiée de chaque mesure (une commande relance les mesures à venir).
fn run(
    host: &mut LiveHost,
    audio: &mut PlaybackEngine,
    bars: &mut BTreeMap<usize, MeasureSnapshot>,
    mut done: impl FnMut(&LiveHost, &BTreeMap<usize, MeasureSnapshot>) -> bool,
    scenario: &str,
) {
    let mut buffer = [0.0; 1024];
    for _ in 0..200_000 {
        for snapshot in host.pump() {
            bars.insert(snapshot.index, snapshot);
        }
        if done(host, bars) {
            return;
        }
        audio.process_buffer(&mut buffer, 2, Instant::now());
    }
    panic!("{scenario}: la lecture hors ligne n'a pas atteint son terme");
}

/// Un profil par fil : les mesures sont indépendantes (un hôte détaché chacune).
fn per_style<T: Send>(work: impl Fn(&StyleProfile) -> T + Sync) -> Vec<(String, T)> {
    let styles = StyleProfile::distributed();
    assert_eq!(styles.len(), 32, "les 32 profils distribués");
    let workers = std::thread::available_parallelism().map_or(4, usize::from);
    let next = AtomicUsize::new(0);
    let mut out: Vec<(usize, String, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(profile) = styles.get(i) else {
                            return mine;
                        };
                        mine.push((i, profile.meta.id.clone(), work(&from_start(profile.clone()))));
                    }
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    out.sort_by_key(|(i, ..)| *i);
    out.into_iter().map(|(_, id, t)| (id, t)).collect()
}

/// Vélocité composée de la piste sur les 8 premières mesures : moyenne par attaque, et moyenne
/// des crêtes (l'attaque la plus forte de chaque mesure).
#[derive(Clone, Copy, Debug)]
struct Loudness {
    mean: f64,
    peak: f64,
    attacks: u32,
}

fn measure(profile: &StyleProfile, seed: u64, intensity: f32) -> [Loudness; 3] {
    let (mut host, mut audio) = host();
    host.apply(EngineCommand::SetWriteheadLookahead(16)).unwrap();
    configure(&mut host, profile);
    host.apply(EngineCommand::SetIntensity(intensity)).unwrap();
    begin(&mut host, seed);
    let mut bars = BTreeMap::new();
    run(
        &mut host,
        &mut audio,
        &mut bars,
        |_, bars| (1..=BARS).all(|i| bars.contains_key(&i)),
        &profile.meta.id,
    );
    let mut attacks = [0u32; 3];
    let mut sum = [0u32; 3];
    let mut peaks = [0u32; 3];
    for snapshot in (1..=BARS).map(|i| &bars[&i]) {
        let mut bar_peak = [0u8; 3];
        for note in &snapshot.notes {
            if let Some(g) = group(note.track) {
                attacks[g] += 1;
                sum[g] += u32::from(note.velocity);
                bar_peak[g] = bar_peak[g].max(note.velocity);
            }
        }
        for g in 0..3 {
            peaks[g] += u32::from(bar_peak[g]);
        }
    }
    std::array::from_fn(|g| Loudness {
        mean: if attacks[g] == 0 { 0.0 } else { f64::from(sum[g]) / f64::from(attacks[g]) },
        peak: f64::from(peaks[g]) / BARS as f64,
        attacks: attacks[g],
    })
}

/// Moyenne sur les graines de la vélocité de chaque piste à chaque cran d'Énergie.
fn loudness_by_level(profile: &StyleProfile) -> [[Loudness; 3]; 5] {
    std::array::from_fn(|level| {
        let runs: Vec<[Loudness; 3]> =
            SEEDS.iter().map(|&seed| measure(profile, seed, LEVELS[level])).collect();
        std::array::from_fn(|g| Loudness {
            mean: runs.iter().map(|r| r[g].mean).sum::<f64>() / runs.len() as f64,
            peak: runs.iter().map(|r| r[g].peak).sum::<f64>() / runs.len() as f64,
            attacks: runs.iter().map(|r| r[g].attacks).sum(),
        })
    })
}

#[test]
fn la_velocite_de_chaque_piste_ne_baisse_jamais_quand_l_energie_monte() {
    let rows = per_style(loudness_by_level);
    let mut failures = Vec::new();
    for (id, levels) in &rows {
        for g in 0..3 {
            let silent = levels.iter().filter(|l| l[g].attacks == 0).count();
            assert!(
                silent == 0 || silent == levels.len(),
                "{id}: la piste {} ne doit pas apparaître ni disparaître avec l'énergie",
                TRACKS[g]
            );
            if silent > 0 {
                // Piste absente du profil.
                continue;
            }
            // Accords et basse : moyenne par attaque. Batterie : crête de la mesure, car un cran de
            // densité de plus ajoute des coups fantômes doux qui baissent la moyenne sans adoucir le jeu.
            let value = |l: &[Loudness; 3]| if g == DRUMS { l[g].peak } else { l[g].mean };
            let curve: Vec<f64> = levels.iter().map(value).collect();
            if curve.windows(2).any(|w| w[1] + VELOCITY_TOLERANCE < w[0]) {
                failures.push(format!("{id} {} : {curve:.1?}", TRACKS[g]));
            }
            // Intense joue plus fort que Très calme, à chaque piste.
            if levels[4][g].mean <= levels[0][g].mean {
                failures.push(format!("{id} {} : Intense pas plus fort que Très calme", TRACKS[g]));
            }
        }
    }
    assert!(failures.is_empty(), "vélocité en baisse avec l'énergie :\n{}", failures.join("\n"));
}

type Content = Vec<(u8, u8, usize, u8)>;

/// Notes de batterie d'une mesure : piste, hauteur, pas, vélocité.
fn drums(snapshot: &MeasureSnapshot) -> Content {
    snapshot
        .notes
        .iter()
        .filter(|n| group(n.track) == Some(DRUMS))
        .map(|n| (n.track, n.pitch, n.start_step, n.velocity))
        .collect()
}

/// Séance jouée jusqu'à `COMMAND_BAR` avec Batterie à `from`, puis `turn` (ou rien), puis
/// `AFTER_BARS` mesures : batterie publiée de chaque mesure, et mesure sous la tête à la commande.
fn play(
    profile: &StyleProfile,
    seed: u64,
    from: u8,
    turn: Option<u8>,
) -> (usize, BTreeMap<usize, Content>) {
    let scenario = &profile.meta.id;
    let (mut host, mut audio) = host();
    configure(&mut host, profile);
    host.apply(EngineCommand::SetPercussionDensity(from)).unwrap();
    begin(&mut host, seed);
    let mut bars = BTreeMap::new();
    run(
        &mut host,
        &mut audio,
        &mut bars,
        |host, _| host.transport_position().bar >= COMMAND_BAR,
        scenario,
    );
    let at = host.transport_position().bar;
    if let Some(level) = turn {
        host.apply(EngineCommand::SetPercussionDensity(level)).unwrap();
    }
    run(
        &mut host,
        &mut audio,
        &mut bars,
        |_, bars| bars.contains_key(&(at + AFTER_BARS)),
        scenario,
    );
    (at, bars.iter().map(|(i, s)| (*i, drums(s))).collect())
}

/// Premier rang (1 = la mesure qui suit celle sous la tête) où les deux séances diffèrent.
fn first_difference(
    at: usize,
    a: &BTreeMap<usize, Content>,
    b: &BTreeMap<usize, Content>,
) -> Option<usize> {
    (at + 1..=at + AFTER_BARS).find(|i| a.get(i) != b.get(i)).map(|i| i - at)
}

/// Cadrans de Batterie : `SetPercussionDensity`, du plus léger au plus chargé ; « Normale » est le défaut du moteur.
const CRANS: [u8; 3] = [0, 1, 2];

/// Pour chaque couple de crans `(from, to)` : `(délai mesuré, rendu différent attendu)`. Le rendu
/// attendu différent est celui où les séances *recommencées* au cran `from` et au cran `to` diffèrent
/// dans la fenêtre observée : sinon le profil rend les deux crans à l'identique (l'arc ou la courbe
/// de densité les ramène au même niveau) et aucune commande ne peut s'entendre.
fn delays(profile: &StyleProfile) -> Vec<(u64, u8, u8, Option<usize>, bool)> {
    let mut out = Vec::new();
    for &seed in &SEEDS {
        let scratch: Vec<_> = CRANS.iter().map(|&level| play(profile, seed, level, None)).collect();
        for &from in &CRANS {
            for &to in CRANS.iter().filter(|&&to| to != from) {
                let (at, before) = &scratch[usize::from(from)];
                let (at_turn, after) = play(profile, seed, from, Some(to));
                assert_eq!(*at, at_turn, "{}: même point de départ", profile.meta.id);
                let (_, reference) = &scratch[usize::from(to)];
                out.push((
                    seed,
                    from,
                    to,
                    first_difference(*at, before, &after),
                    first_difference(*at, before, reference).is_some(),
                ));
            }
        }
    }
    out
}

#[test]
fn un_changement_de_batterie_s_entend_dans_les_deux_mesures_sur_tous_les_profils() {
    let rows = per_style(delays);
    let mut failures = Vec::new();
    let mut effective = 0usize;
    for (id, cases) in &rows {
        let has_percussion = !WITHOUT_PERCUSSION.contains(&id.as_str());
        for &(seed, from, to, delay, expected) in cases {
            if !has_percussion {
                if delay.is_some() {
                    failures.push(format!(
                        "{id} graine {seed} {from}→{to} : un profil sans batterie change"
                    ));
                }
                continue;
            }
            // Légère et Chargée ne sonnent jamais pareil, quelle que soit la graine ; les crans voisins
            // peuvent se confondre là où l'arc ou la courbe de densité les ramènent au même niveau.
            if (from, to) == (0, 2) || (from, to) == (2, 0) {
                assert!(expected, "{id} graine {seed} : Légère et Chargée sonnent pareil");
            }
            if !expected {
                continue;
            }
            effective += 1;
            match delay {
                Some(d) if d <= MAX_PERCUSSION_DELAY => {}
                other => failures.push(format!(
                    "{id} graine {seed} {from}→{to} : délai {other:?} mesures (≤ {MAX_PERCUSSION_DELAY} attendu)"
                )),
            }
        }
    }
    assert!(failures.is_empty(), "batterie entendue trop tard :\n{}", failures.join("\n"));
    // Le test ne passe pas à vide : la plupart des couples de crans changent réellement le rendu.
    assert!(
        effective > rows.len() * SEEDS.len() * 4,
        "trop peu de commandes audibles : {effective}"
    );
}
