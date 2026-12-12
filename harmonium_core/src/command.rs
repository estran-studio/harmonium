//! Interface de commande unique du moteur.
//!
//! Toute commande de jeu ou d'interface (REPL, OSC, studio) est un
//! `EngineCommand` exécuté par l'hôte (`LiveHost::apply`) : une seule façon de
//! piloter le moteur.

use serde::{Deserialize, Serialize};

use crate::events::RecordFormat;

/// Commande de pilotage du moteur, exécutée par l'hôte vivant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EngineCommand {
    // === GLOBAL ===
    /// Fixe le BPM (40 à 300). La surcharge persiste lors des changements d'émotions.
    SetBpm(f32),

    /// Clear the user's BPM override, returning to emotion-mapped BPM
    ResetBpm,

    /// Listening volume (0.0-1.0, linear, clamped): scales what is heard, not what is recorded
    SetMasterVolume(f32),

    /// Set time signature
    SetTimeSignature { numerator: usize, denominator: usize },

    // === MODULE TOGGLES ===
    /// Enable/disable rhythm module
    EnableRhythm(bool),

    /// Enable/disable harmony module
    EnableHarmony(bool),

    /// Enable/disable melody module
    EnableMelody(bool),

    // === MIXER (per-channel) ===
    /// Set channel gain (channel 0-15, gain 0.0-1.0)
    SetChannelGain { channel: u8, gain: f32 },

    /// Set channel mute (channel 0-15)
    SetChannelMute { channel: u8, muted: bool },

    /// Set channel routing (channel 0-15, bank_id: -1 = default bank 0, >=0 = oxisynth bank)
    SetChannelRoute { channel: u8, bank_id: i32 },

    /// Mute/unmute audio output (generation still runs, but output buffer is zeroed)
    SetOutputMute(bool),

    // === RECORDING ===
    /// Start recording (Wav | Midi | MusicXml)
    StartRecording(RecordFormat),

    /// Stop recording (Wav | Midi | MusicXml)
    StopRecording(RecordFormat),

    // === CONTROL MODE (emotion mapping vs direct) ===
    /// Switch to emotion control mode
    UseEmotionMode,

    /// Switch to direct technical control mode
    UseDirectMode,

    /// Set emotional parameters (arousal, valence, density, tension), applied in emotion mode
    SetEmotionParams { arousal: f32, valence: f32, density: f32, tension: f32 },

    // === TIMELINE (Playhead control) ===
    /// Seek to a specific bar number (1-based)
    Seek(usize),

    /// Set loop region (start_bar..=end_bar, 1-based)
    SetLoop { start_bar: usize, end_bar: usize },

    /// Clear loop region
    ClearLoop,

    /// Transport en pause (`true`) ou en marche (`false`), le flux audio continuant : la tête
    /// de lecture, les pistes générées et l'horloge de transport s'arrêtent sur l'échantillon en
    /// cours, les notes jouées (`NoteOn`, poignée MIDI) restent audibles. La reprise repart du
    /// même échantillon. `LiveHost::pause` arrête au contraire le flux : aucun son, notes jouées
    /// comprises.
    SetTransportPaused(bool),

    /// Generate a new melody with a fresh random seed.
    /// Resets the entire session to bar 1 with new random content.
    NewMelody,

    /// Set an explicit seed and regenerate from bar 1.
    /// Used for reproducible sessions (e.g. restoring a saved track).
    SetSeed(u64),

    // === PLAYHEAD (soft seek) ===
    /// Seek playhead to a bar WITHOUT resetting the writehead.
    /// Re-fills the ring buffer from the writehead's committed ScoreTimeline.
    SeekPlayhead(usize),

    // === WRITEHEAD ===
    /// Set the writehead lookahead distance (minimum 4 bars)
    SetWriteheadLookahead(usize),

    // === TEMPO AUDIBLE ET GROOVE ===
    /// Swing des croches (0,5 = droit, 0,75 = très marqué ; borné), audible à la mesure suivante.
    SetSwing(f32),

    /// Rend le swing au profil : la courbe selon le tempo (A6) ou le rapport de la variante de
    /// session, au lieu du rapport imposé par `SetSwing`. Audible à la mesure suivante, sans
    /// `Seek` ; sans `SetSwing` préalable, ne change rien.
    ClearSwing,

    /// Tempo audible : saut à la prochaine pulsation (`ramp_pulses == 0`) ou rampe linéaire sur
    /// `ramp_pulses` pulsations. Prime sur le tempo des mesures jusqu'à `ClearAudibleTempo`.
    SetAudibleTempo { bpm: f32, ramp_pulses: u8 },

    /// Rend le tempo des mesures à la prochaine pulsation.
    ClearAudibleTempo,

    // === STYLE ===
    /// Installe un profil validé et sélectionne le générateur de profils.
    SetStyleProfile(Box<crate::style_profile::StyleProfile>),

    /// Densité de percussion (`0..=2`), audible à la mesure suivante.
    SetPercussionDensity(u8),

    /// Énergie du style (`0..=1`), audible à la mesure suivante.
    SetIntensity(f32),

    /// Densité de texture (`0..=1`) lue par les courbes `density_*` du profil : allège ou
    /// fournit toutes les pistes qu'elles pilotent (comping, basse, batterie). Audible à la
    /// mesure suivante, sans passer en mode émotions ni toucher à l'intensité ; une valeur
    /// hors plage est bornée, une valeur non finie revient au point neutre (0,5). Rendue au
    /// défaut (0,5) par `SetStyleProfile` et `Reset`.
    SetDensity(f32),

    /// Impose la variante `index` (de `[[session.variants]]` du profil) au groupe `group`,
    /// quelle que soit la graine, même hors du `when` de la variante ; les autres groupes
    /// gardent leur tirage, sauf ceux dont un `when` cite `group` (ils se retirent parmi leurs
    /// variantes tirables). Rejoue depuis la mesure 1. Refusée si l'indice est inconnu ou d'un
    /// autre groupe.
    ForceSessionVariant { group: String, index: usize },

    /// Comme `ForceSessionVariant`, la variante étant désignée par son nom (`name` de
    /// `[[session.variants]]`) : p. ex. `{ group: "sous_style", name: "up_tempo" }` impose le sous-style
    /// de `wjazzd_swing`, donc le tempo, le kit et l'arc qui en dépendent, que `SetBpm` seul ne change pas.
    ForceSessionVariantNamed { group: String, name: String },

    /// Rend tous les groupes de session au tirage de la graine ; rejoue depuis la mesure 1.
    ClearSessionVariants,

    /// Change à chaud la variante du groupe `group` (désignée par son nom), à la frontière de
    /// chorus (ou d'air) qui suit la tête de lecture : la tête, le tempo, la tonalité, les mesures
    /// déjà jouées et celles d'avant la frontière ne bougent pas, sans rejeu depuis la mesure 1 ;
    /// les mesures déjà composées à partir de la frontière sont recomposées avec la nouvelle
    /// habillage (instrument, voicings, registre, tags, énergie de base). Le choix reste imposé
    /// aux prochaines graines, comme `ForceSessionVariantNamed`. Refusée si le groupe règle le
    /// tempo, la tonalité, l'arc ou des presets Odin (ces groupes ne se changent qu'avec
    /// `ForceSessionVariantNamed`, depuis la mesure 1), si le nom ou le groupe est inconnu, si le
    /// profil n'a pas de variantes, ou avant la première mesure composée.
    ForceSessionVariantNamedAtBoundary { group: String, name: String },

    /// Retire au hasard, à la même frontière et sans rejeu, la variante de chaque groupe
    /// d'habillage hors `keep_groups` (« nouvelle variante ») ; un groupe retiré change toujours
    /// de variante. Les groupes qui règlent le tempo, la tonalité, l'arc ou des presets Odin ne
    /// sont jamais retirés. Le tirage n'est pas imposé aux prochaines graines. Refusée si un
    /// groupe de `keep_groups` est inconnu, si aucun groupe n'est à retirer, si le profil n'a pas
    /// de variantes, ou avant la première mesure composée.
    RedrawSessionVariants { keep_groups: Vec<String> },

    // === UTILITY ===
    /// Back to the active profile's defaults (emotions, direct tempo, swing,
    /// meter), no loop, no imposed audible tempo; replays from bar 1 with
    /// the same seed
    Reset,

    // === NOTES JOUÉES (hors composition et snapshots) ===
    /// Attaque sur la voie jouée dédiée, au prochain callback.
    /// Canal `0..16`, hauteur et vélocité `0..128` ; vélocité zéro = NoteOff.
    NoteOn { channel: u8, note: u8, velocity: u8 },

    /// Relâche une note de la voie jouée, sans toucher aux pistes générées.
    NoteOff { channel: u8, note: u8 },

    /// Coupe immédiatement toutes les voix jouées, pas les pistes générées.
    AllNotesOff,

    /// Programme SoundFont `0..128` de la voie jouée (défaut : 0).
    SetLiveProgram(u8),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_serde_roundtrip() {
        let cmd = EngineCommand::SetBpm(140.0);
        let json = serde_json::to_string(&cmd).unwrap();
        let deserialized: EngineCommand = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, deserialized);
    }

    #[test]
    fn test_emotion_params_command() {
        let cmd = EngineCommand::SetEmotionParams {
            arousal: 0.8,
            valence: 0.5,
            density: 0.7,
            tension: 0.6,
        };
        let json = serde_json::to_string(&cmd).unwrap();
        let deserialized: EngineCommand = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, deserialized);
    }
}
