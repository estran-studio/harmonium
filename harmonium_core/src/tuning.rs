//! Profil actif et paramètres des modèles musicaux.
use serde::{Deserialize, Serialize};

use crate::{
    compose::{
        CellRole,
        accomp_profile::{BassVoice, ChordVoice},
        harmony::ChordDegree,
    },
    style_profile::StyleProfile,
};

/// Version du contrat : 47 (021, intégration du lot 1) réunit en une seule rupture les cinq branches du lot : R2 (#49, reprises de la batterie), G1 (#45, harmonie de
/// `gmd_funk` et `gmd_blues_shuffle`), G2 (#47, sous-styles de la bossa), G3 (#46, sous-styles du swing) et G4 (#44, sous-styles du reggae) ; les autres profils gardent leurs notes, et le champ de données `updated`
/// des variantes de session (date de dernière modification, affichée par le studio) n'agit ni sur la musique ni sur les instantanés. Les versions 42 à 46 n'ont existé que sur ces branches : 46 (021, R2) reprend la batterie de `gmd_country` (tous les sous-styles) et le kit de `gmd_afrocuban` (`cha_cha`,
/// `bolero`, `mambo`, `songo`) sur les références remesurées avec la grosse caisse General MIDI 35 et le tom 41 (le `train_beat` rejoue la
/// grosse caisse de `C_VINCE` et `C_VINCE2`) ; les autres profils gardent leurs notes. 45 (021, G4) donne au profil `gmd_reggae` trois sous-styles (`one_drop`, `rockers`, `steppers` : tempo, arc, banques de basse, de
/// comping et de batterie couplés au sous-style par `when`, patterns de batterie tirés source par source des références du labo). 44 (021, G3) donne à `wjazzd_swing` des sous-styles (`slow`, `medium`, `medium_up`, `up_tempo` : le groupe `rythme` devient `sous_style`, qui règle
/// par `when` le tempo, le kit et l'arc de la graine ; mêmes plages, mêmes poids). 43 (021, G2) donne au profil `gmd_latin_brazilian_bossa` deux sous-styles (`bossa`, `slow_bossa` : tempo, basse, comping, batterie et
/// banque de boucles d'accords par sous-style, une boucle tirée à chaque chorus). 42 (021, G1) donne à `gmd_funk` et `gmd_blues_shuffle` une banque de boucles d'accords étiquetées (funk : vamps à un ou deux accords, ponts, grilles
/// mobiles ; blues : douze mesures de base, à changement rapide, de jazz, mineures) et le groupe de session `grille`. 41 (021, H2) donne au profil `gmd_afrocuban` une banque de boucles d'accords par sous-style (une boucle
/// tirée à chaque chorus sous les étiquettes d'harmonie de la variante `sous_style`) ; les autres profils gardent leurs notes. 40 (021, P4) refait la batterie, le comping et les vélocités du sous-style `train_beat` de `gmd_country`
/// (références « Train Beat » de la banque : caisse claire en croches ou doubles croches, sans grosse caisse) ; les autres
/// sous-styles et les autres profils gardent leurs notes. 39 (021, P3) refait le mambo de `gmd_afrocuban` (kit tiré de la référence corrigée, basse à étendue et
/// accents mesurés, comping plus dense, maracas et timbale dès le niveau `medium`). 38 (021, P2) refait la percussion latine du `son` et du `songo` de `gmd_afrocuban` (tumbao de
/// conga, cloche, güiro, bongo, niveau de la couche latine et du kit d'après Groove2Groove et IEMP) ; les autres sous-styles
/// et les autres profils gardent leurs notes. 37 (021) donne au profil `gmd_afrocuban` des sous-styles (son, cha-cha,
/// bolero, mambo, songo : tempo, kit, énergie, arc, banques de basse, de comping et de batterie
/// couplés au sous-style par `when`) et une clave imposable (P1), ajoute le profil `gmd_country`
/// (N1) et rapproche douze profils des mesures du labo (Q1 et Q2 : vélocités de batterie par
/// voix, basse du bossa, crash du rock, comping du reggae et de la soul, voicings, registre de la
/// basse) ; les autres profils gardent leurs notes. 36 (E18) ne baisse plus la vélocité des accords des 14
/// profils dont la courbe retombait au-delà de la Normale (les 9 traditionnels, `isaac_*`,
/// `nt_desert`), rend le niveau de batterie de l'arc ou de la session relatif au réglage de
/// l'hôte (`gmd_rock`) et fait sonner, quand un niveau de densité de batterie rendrait la mesure
/// à l'identique du niveau inférieur, le coup probabiliste le plus probable du pattern
/// (`hiphop`, `blues_shuffle`, `disco`, `afrobeat`… : le cadran Batterie s'entend à la mesure
/// recomposée), aussi pour `gmd_afrocuban` et `gmd_country` (courbes de vélocité déjà non décroissantes). 35 (E16) publie l'accord réellement joué par une mesure d'intro (vamp) ou
/// de clôture qui joue la piste `Chords` (qualité, notes de l'accord, gammes) au lieu de la seule
/// tonique ; les notes ne changent pas. 34 (020, Q0) retire le swing léger du rock et du hip-hop,
/// accentue comping et basse des 13 accompagnements prioritaires, tient les grooves
/// de batterie par phrase et rapproche basse et accords de la batterie.
/// 33 ajoute A7 (019 : motifs de basse étiquetés et plan de basse tiré à
/// chaque chorus sous les tags de l'arc, grille tirée par chorus, accords de puissance, niveau
/// de densité de batterie par variante d'arc ; `gmd_rock` active ces mécanismes, les autres
/// profils gardent leurs notes). 32 ajoute E12 (019 : mélodie jazz de `wjazzd_swing`, banque de cellules
/// synthétisée depuis des statistiques de la Weimar Jazz Database, rôles de phrase, registre des
/// solos ; les autres profils gardent leurs notes). R2-trad (019, 31) habille par graine les dix
/// profils trad (tempo dans la plage de la tradition, tonalité, instrument de mélodie, comping,
/// basse, voicings de triade, registre, énergie, pieds, kit, arcs sur les tours d'un air ; les airs
/// ne changent pas). 30 réunit R2-jeux (019, réservée 27 : habillages par graine, arcs et phrases
/// des cinq profils de jeu ; `isaac_cellar` reçoit aussi des boucles générées et pédales
/// alternatives) et B1 (019, réservée 28 : `wjazzd_swing` habillé par graine). R2-styles (29)
/// habille les neuf profils `gmd_*` par graine et active le micro-timing par voix et les coups
/// probabilistes. S0 (26) tire la graine d'accompagnement une fois par air après la mélodie ;
/// R1 (25) intègre P1/P2 aux profils `nt_desert`, `isaac_basement`, `isaac_burning` et
/// `isaac_downpour`.
pub const TUNING_VERSION: u32 = 47;

/// Paramètres de réalisation de la mélodie du profil.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MelodyParams {
    pub weight_role_run: u32,
    pub weight_role_arp: u32,
    pub weight_role_turn: u32,
    pub max_continuity_step_distance: i8,
    pub continuity_max_retries: usize,
    pub melody_center_midi: u8,
    pub tonic_midi_min: u8,
    pub tonic_midi_max: u8,
    pub tessitura_min: u8,
    pub tessitura_max: u8,
    pub base_velocity: u8,
    pub strong_eighth_velocity_offset: i8,
    pub even_eighth_velocity_offset: i8,
}
impl Default for MelodyParams {
    fn default() -> Self {
        StyleProfile::default().melody.params
    }
}
impl MelodyParams {
    /// Poids des rôles de cellule libres, tirés par `Free`, `CadOpen` et `CadOther`.
    /// Un poids nul retire le rôle du tirage : sa banque n'est pas exigée.
    #[must_use]
    pub const fn free_role_weights(&self) -> [(CellRole, u32); 3] {
        [
            (CellRole::Run, self.weight_role_run),
            (CellRole::Arp, self.weight_role_arp),
            (CellRole::Turn, self.weight_role_turn),
        ]
    }
}

/// Harmonisation, tessitures et motifs d'accompagnement du profil.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccompanimentParams {
    pub strong_steps: Vec<usize>,
    pub strong_weight: u32,
    pub weak_weight: u32,
    pub tie_priority: Vec<ChordDegree>,
    pub bass: BassVoice,
    pub chords: ChordVoice,
}
impl Default for AccompanimentParams {
    fn default() -> Self {
        match StyleProfile::default().accompaniment {
            Some(a) => a,
            None => Self {
                strong_steps: Vec::new(),
                strong_weight: 0,
                weak_weight: 0,
                tie_priority: Vec::new(),
                bass: BassVoice::default(),
                chords: ChordVoice::default(),
            },
        }
    }
}

/// Source unique des données musicales du générateur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TuningParams {
    #[serde(default)]
    pub profile: StyleProfile,
}

#[derive(Clone, Debug)]
pub struct ValidationError {
    pub field: &'static str,
    pub message: String,
}
impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}
impl TuningParams {
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        self.profile
            .validate()
            .map_err(|error| vec![ValidationError { field: "profile", message: error.to_string() }])
    }
}
