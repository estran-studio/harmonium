//! Pause du transport (`SetTransportPaused`) : la grille et l'horloge s'arrêtent sur
//! l'échantillon en cours, le flux continue et les notes jouées restent audibles. Vraie
//! banque, vrai callback, sans périphérique audio ni attente d'horloge murale.

// Les préparations fallibles sont des assertions de test, jamais du code temps réel.
#![allow(clippy::expect_used)]

use std::time::Instant;

use harmonium::{
    ClockReader, LiveHost,
    playback::{PlaybackEngine, TransportPosition},
};
use harmonium_core::{EngineCommand, MeasureSnapshot};

const SAMPLE_RATE: f64 = 44_100.0;
const CHANNELS: usize = 2;
const FRAMES: usize = 512;
const SOUND_FONT: &[u8] = include_bytes!("../../assets/test.sf2");
const AUDIBLE_ENERGY: f64 = 1e-8;
const SILENT_ENERGY: f64 = 1e-12;
/// Cinq secondes de tampons : les queues de relâchement du moteur généré s'éteignent avant.
const RELEASE_BUFFERS: usize = SAMPLE_RATE as usize * 5 / FRAMES;

struct Rig {
    host: LiveHost,
    playback: PlaybackEngine,
    clock: ClockReader,
    snapshots: Vec<MeasureSnapshot>,
}

impl Rig {
    fn new() -> Self {
        let (mut host, playback) = LiveHost::detached(Some(SOUND_FONT), None, &[], SAMPLE_RATE)
            .expect("création de l'hôte sans périphérique");
        let clock = host.take_clock_reader().expect("lecteur d'horloge disponible");
        host.apply(EngineCommand::SetSeed(47)).expect("graine fixée");
        host.apply(EngineCommand::SetWriteheadLookahead(8)).expect("avance fixée");
        host.apply(EngineCommand::SetBpm(120.0)).expect("tempo fixé");
        Self { host, playback, clock, snapshots: Vec::new() }
    }

    /// Un tour d'hôte : composition puis un tampon rendu.
    fn step(&mut self) -> [f32; FRAMES * CHANNELS] {
        self.snapshots.extend(self.host.pump());
        let mut buffer = [0.0; FRAMES * CHANNELS];
        self.playback.process_buffer(&mut buffer, CHANNELS, Instant::now());
        buffer
    }

    fn pause(&mut self, paused: bool) {
        self.host.apply(EngineCommand::SetTransportPaused(paused)).expect("pause acceptée");
    }
}

fn energy(buffer: &[f32]) -> f64 {
    assert!(buffer.iter().all(|sample| sample.is_finite()), "signal audio fini");
    buffer.iter().map(|sample| f64::from(*sample).powi(2)).sum()
}

fn same_position(a: TransportPosition, b: TransportPosition) -> bool {
    a.bar == b.bar && a.step == b.step
}

#[test]
fn en_pause_la_grille_est_figee_la_musique_se_tait_et_les_notes_jouees_sonnent() {
    let mut rig = Rig::new();
    let mut sender = rig.host.take_note_sender().expect("poignée disponible");
    for _ in 0..200 {
        rig.step();
    }
    let before = rig.host.transport_position();
    assert!(before.bar > 1 || before.step > 0, "la lecture a avancé avant la pause");

    rig.pause(true);
    let mut tail = 0.0_f64;
    for index in 0..RELEASE_BUFFERS {
        let buffer = rig.step();
        assert!(
            same_position(rig.host.transport_position(), before),
            "position figée pendant la pause (tampon {index})"
        );
        assert!(rig.clock.read().holding, "l'horloge publiée signale la pause");
        if index >= RELEASE_BUFFERS - 8 {
            tail = tail.max(energy(&buffer));
        }
    }
    assert!(tail < SILENT_ENERGY, "les pistes générées se taisent pendant la pause");

    sender.set_program(15).expect("programme orgue accepté");
    sender.note_on(0, 60, 110).expect("attaque acceptée");
    for _ in 0..16 {
        assert!(energy(&rig.step()) > AUDIBLE_ENERGY, "la note jouée sonne pendant la pause");
    }
    sender.note_off(0, 60).expect("relâchement accepté");
    let mut released = 0.0_f64;
    for index in 0..RELEASE_BUFFERS {
        let buffer = rig.step();
        if index >= RELEASE_BUFFERS - 8 {
            released = released.max(energy(&buffer));
        }
    }
    assert!(released < SILENT_ENERGY, "la note jouée se relâche pendant la pause");
    assert!(same_position(rig.host.transport_position(), before), "toujours figée");
}

#[test]
fn les_notes_jouees_sonnent_avant_la_premiere_mesure_transport_en_pause() {
    let (mut host, mut playback) = LiveHost::detached(Some(SOUND_FONT), None, &[], SAMPLE_RATE)
        .expect("création de l'hôte sans périphérique");
    host.apply(EngineCommand::SetTransportPaused(true)).expect("pause acceptée");
    host.apply(EngineCommand::SetLiveProgram(15)).expect("programme accepté");
    host.apply(EngineCommand::NoteOn { channel: 0, note: 64, velocity: 110 })
        .expect("attaque acceptée");
    for _ in 0..16 {
        host.pump();
        let mut buffer = [0.0; FRAMES * CHANNELS];
        playback.process_buffer(&mut buffer, CHANNELS, Instant::now());
        assert!(energy(&buffer) > AUDIBLE_ENERGY, "la note jouée sonne sans transport");
        assert_eq!(host.transport_position().bar, 1, "aucune mesure jouée");
        assert_eq!(host.transport_position().step, 0, "aucun pas joué");
    }
}

#[test]
fn la_reprise_repart_du_meme_echantillon_et_decale_l_horloge_de_la_pause() {
    const BEFORE: usize = 137;
    const PAUSED: usize = 300;
    const AFTER: usize = 400;
    let mut reference = Rig::new();
    let mut paused = Rig::new();
    for _ in 0..BEFORE {
        reference.step();
        paused.step();
    }
    paused.pause(true);
    for _ in 0..PAUSED {
        paused.step();
    }
    paused.pause(false);
    let shift = (PAUSED * FRAMES) as u64;
    for index in 0..AFTER {
        reference.step();
        paused.step();
        let (expected, actual) =
            (reference.host.transport_position(), paused.host.transport_position());
        assert!(
            same_position(actual, expected),
            "même position {index} tampons après la reprise : {actual:?} / {expected:?}"
        );
        let (expected, actual) = (reference.clock.read(), paused.clock.read());
        assert!(!actual.holding, "plus de pause publiée après la reprise");
        assert_eq!(actual.pulse_in_bar, expected.pulse_in_bar, "même pulsation");
        assert_eq!(
            actual.next_pulse_frame,
            expected.next_pulse_frame + shift,
            "prochaine pulsation décalée exactement de la pause"
        );
        assert_eq!(actual.plan_instant, expected.plan_instant, "même instant du plan");
        assert_eq!(actual.plan_gap_frames, expected.plan_gap_frames, "la pause n'est pas un écart");
    }
    assert!(
        reference.host.transport_position().bar > 3,
        "plusieurs mesures jouées après la reprise"
    );
    assert_eq!(
        serde_json::to_vec(&paused.snapshots).expect("snapshots avec pause"),
        serde_json::to_vec(&reference.snapshots).expect("snapshots sans pause"),
        "la pause ne change pas la partition composée"
    );
}
