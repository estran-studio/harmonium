//! Le moteur au service d'un jeu web (phase 013) : le jeu est maître du temps et de la sortie.
//!
//! Aucun périphérique, aucun flux cpal : un hôte détaché compose, le playback rend des blocs PCM
//! que la page programme sur **son** `AudioContext`, à l'instant du jeu où ils tombent. La
//! musique ne dérive donc pas de l'horloge jugée : ce sont les mêmes échantillons, ancrés au même
//! temps. Le tempo vient du jeu (une pulsation du profil dure `temps_par_pulsation` temps du jeu) ;
//! un thème change à une frontière que la page choisit, et repart de la mesure 1 de son profil.

use harmonium::{ClockReader, LiveHost, playback::PlaybackEngine};
use harmonium_core::{
    EngineCommand, StyleProfile,
    time_plan::{BarTiming, Swing, Tempo, external::ExternalClock},
};
use web_time::Instant;

#[cfg(target_arch = "wasm32")]
mod web;

/// Le moteur détaché et son playback, rendus bloc par bloc.
pub struct Moteur {
    host: LiveHost,
    playback: PlaybackEngine,
    reader: ClockReader,
    cadence: f64,
    rendues: u64,
    /// Émotions demandées pendant la dernière pulsation d'une mesure, appliquées après la barre.
    differees: Option<[f32; 4]>,
    /// Durée d'une pulsation du profil, en échantillons (pour détecter un moteur figé).
    pulsation_frames: f64,
    relances: u32,
}

impl Moteur {
    /// `banque` : la SoundFont principale ; `percussion` : la banque de percussion (sans elle,
    /// le kit GM du canal 9). `cadence` : la fréquence de l'`AudioContext` de la page.
    ///
    /// # Errors
    /// Banque illisible.
    pub fn nouveau(
        banque: Option<&[u8]>,
        percussion: Option<&[u8]>,
        cadence: f64,
    ) -> Result<Self, String> {
        let (mut host, playback) = LiveHost::detached(banque, percussion, &[], cadence)?;
        let reader = host.take_clock_reader().ok_or("lecteur d'horloge absent")?;
        Ok(Self {
            host,
            playback,
            reader,
            cadence,
            rendues: 0,
            differees: None,
            pulsation_frames: cadence,
            relances: 0,
        })
    }

    /// Tempo à la noire dont une pulsation du profil `profil` dure `secondes` (même formule que
    /// `ExternalClock::tempo_for`, qui compte en frames d'un entier de Hz : ici 100 000 Hz).
    fn tempo(profil: &StyleProfile, secondes: f64) -> Result<Tempo, String> {
        let m = &profil.meter;
        let timing = BarTiming {
            tempo: Tempo::MIN,
            swing: Swing::STRAIGHT,
            numerator: m.time_signature.numerator as u16,
            denominator: m.time_signature.denominator as u16,
            steps: m.steps_per_bar as u16,
            steps_per_pulse: m.steps_per_pulse as u8,
            pulses_per_bar: m.pulses_per_bar as u8,
            ramp_in: false,
        };
        let micro = (secondes * 1_000_000.0).round() as u32;
        let horloge =
            ExternalClock::new(1_000_000, 0, micro.max(1), 1).map_err(|e| e.to_string())?;
        horloge.tempo_for(&timing).ok_or_else(|| {
            format!(
                "une pulsation de {secondes:.4} s donne un tempo hors de 40 à 300 BPM pour {}",
                profil.meta.id
            )
        })
    }

    /// Joue le profil `id` (le prochain bloc rendu en est le premier temps), à la graine donnée, une
    /// pulsation du profil durant `secondes_par_pulsation`, aux émotions `[arousal, valence,
    /// densité, tension]`. Il commence à la mesure `1 + sautees` : les airs ouvrent sur une mesure
    /// presque muette, qui ferait un trou à chaque changement de thème ; `sautees` la passe (une
    /// mesure de jeu, pour rester sur un premier temps).
    ///
    /// # Errors
    /// Profil inconnu, tempo hors de 40 à 300 BPM, file de commandes pleine.
    pub fn theme(
        &mut self,
        id: &str,
        graine: u64,
        secondes_par_pulsation: f64,
        sautees: usize,
        emotions: [f32; 4],
    ) -> Result<(), String> {
        let profil = StyleProfile::named(id).map_err(|e| e.to_string())?;
        let tempo = Self::tempo(&profil, secondes_par_pulsation)?;
        self.pulsation_frames = secondes_par_pulsation * self.cadence;
        self.differees = None;
        self.host.apply(EngineCommand::SetStyleProfile(Box::new(profil)))?;
        self.host.apply(EngineCommand::SetBpm(tempo.bpm()))?;
        self.host.apply(EngineCommand::SetEmotionParams {
            arousal: emotions[0],
            valence: emotions[1],
            density: emotions[2],
            tension: emotions[3],
        })?;
        self.host.apply(EngineCommand::SetSeed(graine))?;
        if sautees > 0 {
            self.host.apply(EngineCommand::Seek(1 + sautees))?;
        }
        Ok(())
    }

    /// Les quatre émotions (0..1, valence −1..1) ; le tempo reste celui du jeu. Elles s'entendent
    /// à la mesure suivante ; demandées pendant la dernière pulsation d'une mesure, elles
    /// attendent la barre : invalider l'avenir au dernier pas fige le moteur (la mesure suivante,
    /// déjà dans l'anneau, est rendue périmée sans que le compositeur la republie).
    ///
    /// # Errors
    /// File de commandes pleine.
    pub fn emotions(&mut self, emotions: [f32; 4]) -> Result<(), String> {
        self.differees = Some(emotions);
        self.appliquer_emotions()
    }

    fn appliquer_emotions(&mut self) -> Result<(), String> {
        let Some([arousal, valence, density, tension]) = self.differees else { return Ok(()) };
        let c = self.reader.read();
        let derniere = c.pulse_in_bar + 1 >= c.pulses_per_bar && !c.holding && self.rendues > 0;
        if derniere {
            return Ok(());
        }
        self.differees = None;
        self.host.apply(EngineCommand::SetEmotionParams { arousal, valence, density, tension })
    }

    /// Change la durée d'une pulsation du profil en cours (tempo du jeu) : dès la mesure suivante.
    ///
    /// # Errors
    /// Tempo hors de 40 à 300 BPM.
    pub fn pulsation(&mut self, secondes: f64) -> Result<(), String> {
        let tempo = Self::tempo(self.host.profile(), secondes)?;
        self.host.apply(EngineCommand::SetBpm(tempo.bpm()))
    }

    /// Rend `frames` échantillons, à la suite des précédents : L puis R (planaire).
    pub fn rendre(&mut self, frames: usize) -> Vec<f32> {
        if self.differees.is_some() {
            let _ = self.appliquer_emotions();
        }
        self.host.pump();
        let mut entrelace = vec![0.0f32; frames * 2];
        self.playback.process_buffer(&mut entrelace, 2, Instant::now());
        self.rendues += frames as u64;
        self.veiller();
        let mut planaire = vec![0.0f32; frames * 2];
        for (i, f) in entrelace.chunks_exact(2).enumerate() {
            planaire[i] = f[0];
            planaire[frames + i] = f[1];
        }
        planaire
    }

    /// Garde-fou : si la pulsation en cours dure plus de deux fois sa durée, le moteur attend une
    /// mesure que le compositeur ne republiera pas ; on le replace sur sa mesure (déterministe).
    fn veiller(&mut self) {
        let c = self.reader.read();
        if c.holding || self.rendues < c.pulse_start_frame {
            return;
        }
        if (self.rendues - c.pulse_start_frame) as f64 > 2.0 * self.pulsation_frames {
            let mesure = self.host.playhead_bar();
            if self.host.apply(EngineCommand::Seek(mesure)).is_ok() {
                self.relances += 1;
            }
        }
    }

    /// Nombre de fois que le garde-fou a dû replacer le moteur (0 en marche normale).
    #[must_use]
    pub fn relances(&self) -> u32 {
        self.relances
    }

    /// Échantillons rendus depuis le début.
    #[must_use]
    pub fn rendues(&self) -> u64 {
        self.rendues
    }

    #[must_use]
    pub fn cadence(&self) -> f64 {
        self.cadence
    }

    /// Mesure (1 pour la première) et pulsation (0 pour la première) en cours de lecture, au
    /// dernier bloc rendu ; pulsations par mesure ; échantillon où la pulsation suivante commence.
    #[must_use]
    pub fn position(&mut self) -> Position {
        let c = self.reader.read();
        Position {
            mesure: c.position.bar,
            pulsation: usize::from(c.pulse_in_bar),
            pulsations_par_mesure: usize::from(c.pulses_per_bar),
            debut_pulsation: c.pulse_start_frame,
            pulsation_suivante: c.next_pulse_frame,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub mesure: usize,
    pub pulsation: usize,
    pub pulsations_par_mesure: usize,
    pub debut_pulsation: u64,
    pub pulsation_suivante: u64,
}
