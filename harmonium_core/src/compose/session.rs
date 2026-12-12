//! Habillage par graine : variantes de session, tirées une fois par graine, qui surchargent des
//! réglages globaux nommés (liste blanche) du profil (section `[session]`, optionnelle).
//!
//! Une graine ne changeait que le rythme du comping et des notes de passage : tempo, tonalité,
//! instruments, voicings, kit et forme étaient fixes par profil. Une **variante** porte un poids
//! et des surcharges ; elle se tire **une fois par graine de session**. Les variantes se
//! rangent en **groupes** : un tirage indépendant par groupe, dans l'ordre où les groupes
//! apparaissent, pour multiplier les combinaisons sans les énumérer (3 tempos × 3 tonalités × 3
//! comping × 2 basses × 2 kits × 3 voicings en 17 variantes). Deux groupes ne peuvent pas
//! régler le même champ (erreur de chargement) : l'ordre des groupes ne décide jamais.
//!
//! Surcharges : tempo (valeur ou sous-plage de `meter.min_bpm..max_bpm`), tonalité et mode (ceux
//! que le profil atteint), programmes par piste, preset Odin par piste, famille de voicings,
//! rapport de swing, registre par piste (octaves), tags de comping, de batterie (phrases et
//! relances comprises), de basse et d'harmonie (boucles d'accords, tirées à chaque chorus), arc nommé (`[session.arcs.<nom>]`), multiplicateurs d'intensité et de
//! densité de base. Algorithme générique : aucun nom de style ni valeur musicale ici.
//!
//! **Qui gagne** (hôte contre variante) :
//!
//! | Réglage | Sans commande de l'hôte | Commande de l'hôte |
//! |---|---|---|
//! | tempo | celui de la variante, base de la courbe `tempo` de `dynamics` | `SetBpm` (tempo direct) l'emporte tel quel ; la rampe de set et la variante n'y touchent plus |
//! | tonalité et mode | ceux de la variante, au premier air de la session | `[fixed_tonality]` (donc une grille utilisateur transposée par lui) l'emporte : la variante est ignorée |
//! | swing | celui de la variante | `SetSwing` l'emporte |
//! | programmes, voicings, registre, tags, arc, intensité, densité | ceux de la variante | aucune commande de l'hôte ne les touche ; un profil de l'hôte sans variante ne les tire pas |
//! | sens de la clave | celui de la variante (`clave`), sinon `[clave].direction` ; `either` se tire par air | `ForceSessionVariant*` sur le groupe qui règle `clave` |
//! | variante d'un groupe | tirée parmi les variantes **tirables** (`when` satisfait par les groupes déjà retenus) | `ForceSessionVariant*` l'emporte, même hors de sa condition ; les groupes qui en dépendent se retirent |
//!
//! **Sous-styles** (phase 021) : `[session] exposed = ["groupe", …]` publie les groupes que l'hôte
//! peut proposer et imposer (le moteur n'en fait rien d'autre que valider : groupes existants,
//! variantes nommées de façon unique) ; `when = { groupe = ["nom", …] }` sur une variante la rend
//! tirable seulement si chaque groupe cité, **qui précède** dans l'ordre d'apparition, a retenu
//! l'un de ces noms (le tirage reste en un passage). Le tirage d'un groupe choisit, sur le flux
//! du groupe, parmi les variantes tirables, poids conservés : sans `when`, ce sont toutes les
//! variantes et le flux est celui d'avant. Imposer une variante ne déplace aucun tirage, sauf
//! ceux des groupes dont une variante cite le groupe imposé.
//!
//! Le tirage vient du RNG injecté (deux entiers de 32 bits, **seulement si le profil a des
//! variantes** : sans elles le flux est celui d'avant), puis de flux ChaCha8 dérivés de cette
//! graine, un par groupe : le seek et le rejeu retrouvent la même variante.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use super::{
    accomp_profile::{ChordVoicing, require},
    arc::{ArcVariant, ChorusArc, TagWeight, validate_tags},
    phrase::ClaveDirection,
};
use crate::{
    algo::RngCore,
    odin::OdinTrackSpec,
    ornaments::mix,
    style_profile::{FixedTonality, ProfileError, ProfileInstruments, StyleProfile},
    timeline::{Measure, TrackId},
    tuning::AccompanimentParams,
};

/// Nombre maximal de variantes d'un profil.
pub const MAX_SESSION_VARIANTS: usize = 64;
/// Nombre maximal de groupes (tirages indépendants).
pub const MAX_SESSION_GROUPS: usize = 16;
/// Nombre maximal d'arcs nommés.
pub const MAX_SESSION_ARCS: usize = 16;
/// Décalage de registre maximal par piste, en octaves.
pub const MAX_REGISTER_OCTAVES: i8 = 1;

const GROUP_STREAM: u64 = 0x5345_4752;
const TEMPO_STREAM: u64 = 0x5345_5450;
/// Nombre maximal de combinaisons des variantes des groupes cités par les `when` d'un groupe.
pub const MAX_WHEN_COMBINATIONS: usize = 1024;
const REDRAW_STREAM: u64 = 0x5345_5244;

const DEFAULT_GROUP: &str = "main";

fn default_group() -> String {
    DEFAULT_GROUP.to_owned()
}

const fn default_weight() -> u32 {
    1
}

/// Vrai pour une date calendaire `AAAA-MM-JJ` (année de quatre chiffres, mois et jour existants,
/// années bissextiles comprises).
fn is_iso_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| {
        let digits = &text[range];
        digits.bytes().all(|b| b.is_ascii_digit()).then(|| digits.parse::<u32>().ok()).flatten()
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// Tempo d'une variante : une valeur, ou une sous-plage dont la graine tire un BPM entier.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionTempo {
    Fixed(f32),
    Range([f32; 2]),
}

/// Programmes qui remplacent ceux de `[instruments]` : seuls les champs présents changent.
/// Sert aux variantes de session (toute la session) et aux variantes de l'arc (un chorus).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub melody_program: Option<u8>,
    /// Exige `instruments.countermelody_program` dans le profil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub countermelody_program: Option<u8>,
    /// Exige `instruments.chords_program` dans le profil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chords_program: Option<u8>,
    /// Exige `instruments.bass_program` dans le profil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bass_program: Option<u8>,
    /// Banque du kit de percussion (`128` : kit GM).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percussion_bank: Option<u16>,
    /// Programme du kit : baguettes, balais, kit électronique…
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percussion_program: Option<u8>,
}

impl InstrumentOverride {
    /// `base` dont les champs présents sont remplacés.
    #[must_use]
    pub fn apply(&self, base: ProfileInstruments) -> ProfileInstruments {
        ProfileInstruments {
            melody_program: self.melody_program.unwrap_or(base.melody_program),
            countermelody_program: self.countermelody_program.or(base.countermelody_program),
            chords_program: self.chords_program.or(base.chords_program),
            bass_program: self.bass_program.or(base.bass_program),
            percussion_bank: self.percussion_bank.unwrap_or(base.percussion_bank),
            percussion_program: self.percussion_program.unwrap_or(base.percussion_program),
        }
    }

    /// Champs réglés (nom du champ), pour détecter deux groupes qui règlent le même.
    fn claims(&self) -> impl Iterator<Item = &'static str> {
        [
            ("melody_program", self.melody_program.is_some()),
            ("countermelody_program", self.countermelody_program.is_some()),
            ("chords_program", self.chords_program.is_some()),
            ("bass_program", self.bass_program.is_some()),
            ("percussion_bank", self.percussion_bank.is_some()),
            ("percussion_program", self.percussion_program.is_some()),
        ]
        .into_iter()
        .filter_map(|(name, set)| set.then_some(name))
    }

    /// Valide contre le profil ; `field` : chemin de la surcharge.
    pub(crate) fn validate(&self, profile: &StyleProfile, field: &str) -> Result<(), ProfileError> {
        let base = &profile.instruments;
        for (name, program, present) in [
            ("melody_program", self.melody_program, true),
            (
                "countermelody_program",
                self.countermelody_program,
                base.countermelody_program.is_some(),
            ),
            ("chords_program", self.chords_program, base.chords_program.is_some()),
            ("bass_program", self.bass_program, base.bass_program.is_some()),
            ("percussion_program", self.percussion_program, true),
        ] {
            let Some(program) = program else { continue };
            require(program <= 127, format!("{field}.{name}"), "programme MIDI dans 0..127")?;
            require(
                present,
                format!("{field}.{name}"),
                "le profil ne joue pas cette piste (aucun programme dans [instruments])",
            )?;
        }
        require(
            self.percussion_bank.is_none_or(|bank| bank <= 255),
            format!("{field}.percussion_bank"),
            "banque SF2 dans 0..255",
        )
    }
}

/// Une variante de session : poids et surcharges (chaque champ omis laisse le profil tel quel).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionVariant {
    /// Groupe : un tirage par groupe, les groupes se combinent.
    #[serde(default = "default_group")]
    pub group: String,
    /// Nom lisible, publié avec la variante tirée.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Date de dernière modification de la variante (`AAAA-MM-JJ`), pour l'affichage d'un hôte :
    /// donnée de provenance, non revendiquée, sans effet sur la musique ni sur les snapshots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    /// Poids du tirage dans le groupe.
    #[serde(default = "default_weight")]
    pub weight: u32,
    /// Tempo : remplace `meter.default_bpm` comme base de la courbe `tempo` de `dynamics`,
    /// sauf tempo direct de l'hôte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bpm: Option<SessionTempo>,
    /// Tonalité et mode du premier air ; ignorés sous `[fixed_tonality]`. Le mode doit être
    /// atteignable par le profil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tonality: Option<FixedTonality>,
    /// Programmes SoundFont par piste, kit de percussion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instruments: Option<InstrumentOverride>,
    /// Zones Odin qui remplacent celles de `[odin.<Piste>]` (jeux seulement).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub odin: BTreeMap<TrackId, OdinTrackSpec>,
    /// Famille de voicings du comping (`accompaniment.chords.voicing`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voicing: Option<ChordVoicing>,
    /// Rapport de swing (`0,5..=0,75`), sauf `SetSwing` de l'hôte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<f32>,
    /// Décalage de registre par piste mélodique, en octaves (`-1..=1`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub register_octaves: BTreeMap<TrackId, i8>,
    /// Tags de comping autorisés, pondérés (motifs et phrases) ; l'arc du chorus, s'il en
    /// déclare, passe devant.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comping: Vec<TagWeight>,
    /// Tags de batterie autorisés, pondérés (patterns, phrases et relances) ; l'arc du chorus,
    /// s'il en déclare, passe devant.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub percussion: Vec<TagWeight>,
    /// Tags de basse autorisés, pondérés (motifs et gabarits) ; l'arc du chorus, s'il en
    /// déclare, passe devant. Sous des tags, le plan de basse se tire à chaque chorus.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bass: Vec<TagWeight>,
    /// Étiquettes de boucles d'accords autorisées, pondérées (`harmony.parts.<partie>.loops[].tag`) ;
    /// l'arc du chorus, s'il en déclare, passe devant. Sous des étiquettes, chaque chorus tire sa
    /// boucle parmi celles de la partie qui en portent une ; une partie sans boucle étiquetée
    /// (grille de l'utilisateur) garde la sienne.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub harmony: Vec<TagWeight>,
    /// Arc nommé (`[session.arcs.<nom>]`) qui remplace `[arc]` pour la session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arc: Option<String>,
    /// Multiplicateur de base de l'intensité lue par `dynamics` (comme celui de l'arc ; pas le
    /// tempo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intensity: Option<f32>,
    /// Multiplicateur de base de la densité rythmique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<f32>,
    /// Niveau de densité de batterie (`0..=2`) imposé à la session, décalé du réglage de batterie
    /// de l'hôte comme celui de l'arc ; celui du chorus de l'arc, s'il en déclare un, passe devant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percussion_density: Option<u8>,
    /// Condition de tirage : `{ groupe = ["nom", …] }`, la variante n'est tirable que si chaque
    /// groupe cité (qui précède dans l'ordre d'apparition) a retenu, tiré ou imposé, l'un des
    /// noms listés. Une variante imposée par l'hôte l'emporte même hors de sa condition.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub when: BTreeMap<String, Vec<String>>,
    /// Sens de la clave de la session : remplace `[clave].direction` (exige `[clave]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clave: Option<ClaveDirection>,
}

impl Default for SessionVariant {
    /// Variante du groupe `main`, de poids 1, sans surcharge : de quoi construire un profil en
    /// mémoire (`SessionVariant { bpm: .., ..Default::default() }`).
    fn default() -> Self {
        Self {
            group: default_group(),
            name: String::new(),
            updated: None,
            weight: default_weight(),
            bpm: None,
            tonality: None,
            instruments: None,
            odin: BTreeMap::new(),
            voicing: None,
            swing: None,
            register_octaves: BTreeMap::new(),
            comping: Vec::new(),
            percussion: Vec::new(),
            bass: Vec::new(),
            harmony: Vec::new(),
            arc: None,
            intensity: None,
            density: None,
            percussion_density: None,
            when: BTreeMap::new(),
            clave: None,
        }
    }
}

impl SessionVariant {
    /// Champs réglés, pour détecter deux groupes qui règlent le même.
    fn claims(&self) -> Vec<(String, String)> {
        let mut claims: Vec<(String, String)> = Vec::new();
        let mut claim = |field: &str, key: String| claims.push((field.to_owned(), key));
        if self.bpm.is_some() {
            claim("bpm", "bpm".into());
        }
        if self.tonality.is_some() {
            claim("tonality", "tonality".into());
        }
        if let Some(instruments) = &self.instruments {
            for name in instruments.claims() {
                claim(&format!("instruments.{name}"), format!("instruments.{name}"));
            }
        }
        for track in self.odin.keys() {
            claim(&format!("odin.{}", track.name()), format!("odin.{}", track.name()));
        }
        if self.voicing.is_some() {
            claim("voicing", "voicing".into());
        }
        if self.swing.is_some() {
            claim("swing", "swing".into());
        }
        for track in self.register_octaves.keys() {
            let key = format!("register_octaves.{}", track.name());
            claim(&key.clone(), key);
        }
        if !self.comping.is_empty() {
            claim("comping", "comping".into());
        }
        if !self.percussion.is_empty() {
            claim("percussion", "percussion".into());
        }
        if !self.bass.is_empty() {
            claim("bass", "bass".into());
        }
        if !self.harmony.is_empty() {
            claim("harmony", "harmony".into());
        }
        if self.arc.is_some() {
            claim("arc", "arc".into());
        }
        if self.intensity.is_some() {
            claim("intensity", "intensity".into());
        }
        if self.density.is_some() {
            claim("density", "density".into());
        }
        if self.percussion_density.is_some() {
            claim("percussion_density", "percussion_density".into());
        }
        if self.clave.is_some() {
            claim("clave", "clave".into());
        }
        claims
    }
}

/// Section `[session]` du profil.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileSession {
    /// Groupes que l'hôte peut proposer à l'utilisateur et imposer (`ForceSessionVariantNamed`).
    /// Le moteur ne s'en sert que pour valider (groupes existants, variantes nommées de façon
    /// unique) ; c'est une donnée publiée pour l'hôte.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exposed: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<SessionVariant>,
    /// Arcs que les variantes nomment (même schéma que `[arc]`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arcs: BTreeMap<String, ChorusArc>,
}

/// Variante tirée, telle que les snapshots la publient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawnVariant {
    pub group: String,
    /// Indice dans `[[session.variants]]`.
    pub index: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// Base de session lue par l'arc : multiplicateurs et tags de repli (utilisés quand le chorus
/// n'en déclare pas), et variante neutre pour une session sans arc.
#[derive(Clone, Debug)]
pub(crate) struct SessionBase {
    pub(crate) intensity: f32,
    pub(crate) density: f32,
    pub(crate) comping: Vec<TagWeight>,
    pub(crate) percussion: Vec<TagWeight>,
    pub(crate) bass: Vec<TagWeight>,
    pub(crate) harmony: Vec<TagWeight>,
    pub(crate) percussion_density: Option<u8>,
    pub(crate) neutral: ArcVariant,
}

/// Résultat du tirage d'une graine : variantes retenues et surcharges résolues.
#[derive(Clone, Debug)]
pub struct SessionDraw {
    seed: u64,
    drawn: Vec<DrawnVariant>,
    tempo: Option<f32>,
    tonality: Option<FixedTonality>,
    instruments: Option<ProfileInstruments>,
    swing: Option<f32>,
    registers: Vec<(TrackId, i8)>,
    accompaniment: Option<AccompanimentParams>,
    odin: BTreeMap<TrackId, OdinTrackSpec>,
    arc: Option<String>,
    clave: Option<ClaveDirection>,
    base: Option<SessionBase>,
}

impl SessionDraw {
    /// Variantes tirées, une par groupe, dans l'ordre des groupes.
    #[must_use]
    pub fn variants(&self) -> &[DrawnVariant] {
        &self.drawn
    }

    /// Graine de la session pour les flux dérivés.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Variantes tirées sous forme `(groupe, indice)`, comme [`ProfileSession::draw_forced`] les
    /// reçoit : de quoi refaire ce tirage à l'identique ou n'en changer qu'un groupe.
    #[must_use]
    pub fn forced_indices(&self) -> Vec<(String, usize)> {
        self.drawn.iter().map(|variant| (variant.group.clone(), variant.index)).collect()
    }

    /// Tempo tiré (BPM), s'il est réglé par une variante.
    #[must_use]
    pub const fn tempo(&self) -> Option<f32> {
        self.tempo
    }

    /// Tonalité et mode tirés (ignorés sous `[fixed_tonality]`).
    #[must_use]
    pub const fn tonality(&self) -> Option<FixedTonality> {
        self.tonality
    }

    /// Programmes de la session, si une variante en règle.
    #[must_use]
    pub const fn instruments(&self) -> Option<ProfileInstruments> {
        self.instruments
    }

    /// Rapport de swing tiré.
    #[must_use]
    pub const fn swing(&self) -> Option<f32> {
        self.swing
    }

    /// Décalages de registre `(piste, octaves)`.
    #[must_use]
    pub fn registers(&self) -> &[(TrackId, i8)] {
        &self.registers
    }

    /// Nom de l'arc choisi, s'il y en a un.
    #[must_use]
    pub fn arc_name(&self) -> Option<&str> {
        self.arc.as_deref()
    }

    /// Sens de la clave imposé par la variante tirée : remplace `[clave].direction` pour la
    /// session.
    #[must_use]
    pub const fn clave(&self) -> Option<ClaveDirection> {
        self.clave
    }

    /// Spécification Odin tirée pour `track`, si une variante la remplace.
    #[must_use]
    pub fn odin(&self, track: TrackId) -> Option<&OdinTrackSpec> {
        self.odin.get(&track)
    }

    /// Zones Odin que la variante tirée met à la place de celles du profil, par piste.
    #[must_use]
    pub const fn odin_overrides(&self) -> &BTreeMap<TrackId, OdinTrackSpec> {
        &self.odin
    }

    /// Accompagnement avec la famille de voicings tirée, si une variante en règle une.
    pub(crate) fn accompaniment(&self) -> Option<&AccompanimentParams> {
        self.accompaniment.as_ref()
    }

    /// Base lue par l'arc ; `None` quand aucune variante ne règle intensité, densité ni tags.
    pub(crate) fn base(&self) -> Option<&SessionBase> {
        self.base.as_ref()
    }

    /// Décale les pistes mélodiques de leur registre tiré (octaves entières, hauteurs de la
    /// mesure ; une note qui sortirait de `0..=127` garde sa hauteur).
    pub(crate) fn shift_registers(&self, measure: &mut Measure) {
        for &(track, octaves) in &self.registers {
            let delta = i16::from(octaves) * 12;
            for note in measure.tracks.get_mut(&track).into_iter().flatten() {
                let pitch = i16::from(note.pitch) + delta;
                if (0..=127).contains(&pitch) {
                    note.pitch = pitch as u8;
                }
            }
        }
    }
}

/// Tirage pondéré d'un indice avec le flux dérivé `seed` ; `weights` est non vide (validé).
fn pick(weights: &[u32], seed: u64) -> usize {
    let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    let mut pick = ChaCha8Rng::seed_from_u64(seed).next_range_u64(0..total.max(1));
    for (index, &weight) in weights.iter().enumerate() {
        if pick < u64::from(weight) {
            return index;
        }
        pick -= u64::from(weight);
    }
    weights.len() - 1
}

impl ProfileSession {
    /// Vrai sans variante ni arc nommé : le profil n'a pas d'habillage par graine.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.variants.is_empty() && self.arcs.is_empty()
    }

    /// Groupes dans l'ordre de première apparition.
    fn groups(&self) -> Vec<&str> {
        let mut groups: Vec<&str> = Vec::new();
        for variant in &self.variants {
            if !groups.contains(&variant.group.as_str()) {
                groups.push(&variant.group);
            }
        }
        groups
    }

    /// Tire une variante par groupe avec la graine de session `seed` et résout les surcharges.
    /// Profil validé : aucune erreur possible.
    #[must_use]
    pub fn draw(&self, profile: &StyleProfile, seed: u64) -> SessionDraw {
        self.draw_forced(profile, seed, &[])
    }

    /// Vérifie qu'une variante imposée (`index` dans `[[session.variants]]`) existe et
    /// appartient au groupe `group`.
    ///
    /// # Errors
    /// Indice hors de la liste ou variante d'un autre groupe.
    pub fn check_forced(&self, group: &str, index: usize) -> Result<(), String> {
        match self.variants.get(index) {
            None => Err(format!(
                "variante {index} inconnue : le profil en compte {}",
                self.variants.len()
            )),
            Some(variant) if variant.group != group => Err(format!(
                "la variante {index} est du groupe « {} », pas de « {group} »",
                variant.group
            )),
            Some(_) => Ok(()),
        }
    }

    /// Indice de la variante nommée `name` du groupe `group` (la première de ce nom).
    ///
    /// # Errors
    /// Aucune variante de ce nom dans ce groupe ; le message liste les noms du groupe.
    pub fn resolve_named(&self, group: &str, name: &str) -> Result<usize, String> {
        let members = || self.variants.iter().enumerate().filter(|(_, v)| v.group == group);
        members().find(|(_, v)| v.name == name).map(|(i, _)| i).ok_or_else(|| {
            let names: Vec<&str> = members().map(|(_, v)| v.name.as_str()).collect();
            if names.is_empty() {
                format!("groupe « {group} » inconnu")
            } else {
                format!(
                    "aucune variante « {name} » dans le groupe « {group} » : {}",
                    names.join(", ")
                )
            }
        })
    }

    /// Ce qui empêche de changer le groupe `group` sans repartir de la mesure 1, `None` s'il se
    /// change à chaud : une variante du groupe qui règle le tempo, la tonalité, l'arc ou les
    /// zones Odin lie le groupe à la ligne du temps ou à un état que le callback ne reçoit pas
    /// par mesure. Le test porte sur le groupe entier, pas sur la variante en vigueur : « quelle
    /// variante tient le tempo » ne doit pas décider si le groupe se change.
    #[must_use]
    pub fn hot_swap_blocker(&self, group: &str) -> Option<&'static str> {
        let members = || self.variants.iter().filter(|variant| variant.group == group);
        if members().any(|variant| variant.bpm.is_some()) {
            Some("le tempo")
        } else if members().any(|variant| variant.tonality.is_some()) {
            Some("la tonalité")
        } else if members().any(|variant| variant.arc.is_some()) {
            Some("l'arc")
        } else if members().any(|variant| !variant.odin.is_empty()) {
            Some("les presets Odin")
        } else {
            None
        }
    }

    /// Groupes, dans l'ordre d'apparition, dont une variante a un `when` qui cite `group`, ou un
    /// groupe lui-même dépendant : ce que le changement de `group` oblige à retirer.
    fn dependents_of(&self, group: &str) -> Vec<&str> {
        let mut changed = vec![group];
        let mut dependents = Vec::new();
        for candidate in self.groups() {
            let cites =
                self.variants.iter().filter(|variant| variant.group == candidate).any(|variant| {
                    variant.when.keys().any(|cited| changed.contains(&cited.as_str()))
                });
            if cites {
                changed.push(candidate);
                dependents.push(candidate);
            }
        }
        dependents
    }

    /// Premier groupe qui dépend de `group` (`when`, de proche en proche) et ne se change pas à
    /// chaud, avec la raison ([`Self::hot_swap_blocker`]) : changer `group` obligerait à le
    /// retirer, donc à déplacer le tempo, la tonalité, l'arc ou les presets Odin.
    fn hot_swap_pin(&self, group: &str) -> Option<(&str, &'static str)> {
        self.dependents_of(group)
            .into_iter()
            .find_map(|dependent| self.hot_swap_blocker(dependent).map(|what| (dependent, what)))
    }

    /// Vérifie que `group` existe et se change à chaud (voir [`Self::hot_swap_blocker`]) : il ne
    /// règle ni le tempo, ni la tonalité, ni l'arc, ni les presets Odin, et aucun groupe qui le
    /// cite par `when` ne le fait non plus (le changer retirerait ce dernier).
    ///
    /// # Errors
    /// Groupe inconnu, groupe qui règle le tempo, la tonalité, l'arc ou les presets Odin, ou
    /// dont dépend (`when`) un tel groupe.
    pub fn check_hot_swap(&self, group: &str) -> Result<(), String> {
        if !self.variants.iter().any(|variant| variant.group == group) {
            return Err(format!("groupe « {group} » inconnu"));
        }
        if let Some(what) = self.hot_swap_blocker(group) {
            return Err(format!(
                "le groupe « {group} » règle {what} : il ne se change pas sans repartir de la \
                 mesure 1 (ForceSessionVariantNamed)"
            ));
        }
        match self.hot_swap_pin(group) {
            None => Ok(()),
            Some((dependent, what)) => Err(format!(
                "le groupe « {group} » conditionne (`when`) le groupe « {dependent} », qui règle \
                 {what} : il ne se change pas sans repartir de la mesure 1 \
                 (ForceSessionVariantNamed)"
            )),
        }
    }

    /// Tirage où `group` prend la variante `index`, tout le reste du tirage `current` tenant : la
    /// graine de session est gardée, donc aucun autre flux (tempo de plage compris) ne bouge. Même
    /// modèle que `ForceSessionVariant*` : la variante imposée l'emporte, même hors de son
    /// `when` ; les groupes qui en dépendent (`when`, de proche en proche) sont retirés depuis la
    /// graine parmi leurs variantes tirables, sauf ceux de `imposed` (variantes imposées par
    /// l'hôte, `(groupe, indice)`), qui gardent leur variante.
    ///
    /// # Errors
    /// Indice inconnu, variante d'un autre groupe, ou groupe qui ne se change pas à chaud.
    pub fn draw_with(
        &self,
        profile: &StyleProfile,
        current: &SessionDraw,
        group: &str,
        index: usize,
        imposed: &[(String, usize)],
    ) -> Result<SessionDraw, String> {
        self.check_forced(group, index)?;
        self.check_hot_swap(group)?;
        let dependents = self.dependents_of(group);
        let mut forced = current.forced_indices();
        forced.retain(|(name, _)| {
            name != group
                && (!dependents.contains(&name.as_str())
                    || imposed.iter().any(|(held, _)| held == name))
        });
        forced.push((group.to_owned(), index));
        Ok(self.draw_forced(profile, current.seed(), &forced))
    }

    /// Nouveau tirage au hasard des groupes d'habillage, hors `keep` : ceux-là, et tout groupe qui
    /// ne se change pas à chaud ([`Self::hot_swap_blocker`], ou cité par le `when` d'un groupe qui
    /// ne s'y prête pas) ou n'a qu'une variante, gardent la leur. Un groupe retiré change
    /// toujours de variante (le tirage exclut celle en vigueur, pondéré par les poids des
    /// autres), parmi celles que son `when` permet avec les variantes déjà retenues ; un groupe
    /// de `keep` garde la sienne même si le tirage d'un groupe qu'il cite la rend hors condition
    /// (comme une variante imposée). La graine de session est gardée ; `draw_index` (rang de
    /// ce tirage dans la séance) dérive le flux : la même suite de commandes redonne la même suite
    /// de tirages.
    ///
    /// # Errors
    /// Groupe de `keep` inconnu, ou aucun groupe à retirer (rien ne changerait).
    pub fn redraw(
        &self,
        profile: &StyleProfile,
        current: &SessionDraw,
        keep: &[String],
        draw_index: u64,
    ) -> Result<SessionDraw, String> {
        let groups = self.groups();
        if let Some(unknown) = keep.iter().find(|name| !groups.contains(&name.as_str())) {
            return Err(format!("groupe « {unknown} » inconnu : {}", groups.join(", ")));
        }
        let mut forced = current.forced_indices();
        let mut retained: HashMap<&str, usize> = HashMap::new();
        let mut redrawn = 0;
        for (group_index, group) in groups.into_iter().enumerate() {
            let Some(&(_, held)) = forced.iter().find(|(name, _)| name == group) else { continue };
            retained.insert(group, held);
            if keep.iter().any(|name| name == group)
                || self.hot_swap_blocker(group).is_some()
                || self.hot_swap_pin(group).is_some()
            {
                continue;
            }
            let permitted = |index: &usize| self.permits(&self.variants[*index], &retained);
            let others: Vec<(usize, u32)> = self
                .variants
                .iter()
                .enumerate()
                .filter(|(index, variant)| {
                    variant.group == group && *index != held && permitted(index)
                })
                .map(|(index, variant)| (index, variant.weight))
                .collect();
            if others.is_empty() {
                // Variante unique, ou seule permise par le `when` (un profil validé en garde
                // toujours une, qui est alors celle en vigueur).
                continue;
            }
            let weights: Vec<u32> = others.iter().map(|&(_, weight)| weight).collect();
            let stream =
                mix(mix(mix(current.seed(), REDRAW_STREAM), draw_index), group_index as u64);
            let (picked, _) = others[pick(&weights, stream)];
            forced.retain(|(name, _)| name != group);
            forced.push((group.to_owned(), picked));
            retained.insert(group, picked);
            redrawn += 1;
        }
        if redrawn == 0 {
            return Err(
                "aucun groupe à retirer : tous sont gardés, liés au tempo, à la tonalité, \
                        à l'arc ou aux presets Odin, ou n'ont qu'une variante"
                    .to_owned(),
            );
        }
        Ok(self.draw_forced(profile, current.seed(), &forced))
    }

    /// Comme [`Self::draw`], avec des variantes imposées `(groupe, indice)` : le groupe garde la
    /// variante imposée au lieu de tirer, même hors de son `when`. Les flux de tirage sont
    /// dérivés du groupe : imposer une variante ne déplace aucun autre tirage (tempo de plage
    /// compris), sauf ceux des groupes dont le `when` cite le groupe imposé.
    #[must_use]
    pub fn draw_forced(
        &self,
        profile: &StyleProfile,
        seed: u64,
        forced: &[(String, usize)],
    ) -> SessionDraw {
        let mut draw = SessionDraw {
            seed,
            drawn: Vec::new(),
            tempo: None,
            tonality: None,
            instruments: None,
            swing: None,
            registers: Vec::new(),
            accompaniment: None,
            odin: BTreeMap::new(),
            arc: None,
            clave: None,
            base: None,
        };
        let (mut intensity, mut density) = (None, None);
        let mut percussion_density = None;
        let (mut comping, mut percussion, mut bass, mut harmony): (
            Vec<TagWeight>,
            Vec<TagWeight>,
            Vec<TagWeight>,
            Vec<TagWeight>,
        ) = Default::default();
        let mut retained: HashMap<&str, usize> = HashMap::new();
        for (group_index, group) in self.groups().into_iter().enumerate() {
            let members: Vec<(usize, &SessionVariant)> = self
                .variants
                .iter()
                .enumerate()
                .filter(|(_, variant)| variant.group == group)
                .collect();
            // Tirables : celles dont le `when` est satisfait par les groupes déjà retenus. Un
            // profil validé en garde au moins une ; sans `when`, ce sont toutes les variantes.
            let drawable: Vec<(usize, &SessionVariant)> = members
                .iter()
                .copied()
                .filter(|(_, variant)| self.permits(variant, &retained))
                .collect();
            let pool = if drawable.is_empty() { &members } else { &drawable };
            let weights: Vec<u32> = pool.iter().map(|(_, variant)| variant.weight).collect();
            let picked = pick(&weights, mix(mix(seed, GROUP_STREAM), group_index as u64));
            // Une variante imposée l'emporte, même hors de sa condition.
            let (index, variant) = forced
                .iter()
                .rev()
                .find(|(name, _)| name == group)
                .and_then(|(_, index)| members.iter().copied().find(|(i, _)| i == index))
                .unwrap_or(pool[picked]);
            retained.insert(group, index);
            draw.drawn.push(DrawnVariant {
                group: group.to_owned(),
                index,
                name: variant.name.clone(),
            });
            draw.clave = variant.clave.or(draw.clave);
            if let Some(tempo) = variant.bpm {
                draw.tempo = Some(match tempo {
                    SessionTempo::Fixed(bpm) => bpm,
                    SessionTempo::Range([low, high]) => {
                        let steps = (high - low).floor().max(0.0) as u64;
                        let mut rng = ChaCha8Rng::seed_from_u64(mix(
                            mix(seed, TEMPO_STREAM),
                            group_index as u64,
                        ));
                        low + rng.next_range_u64(0..steps + 1) as f32
                    }
                });
            }
            draw.tonality = variant.tonality.or(draw.tonality);
            if let Some(overrides) = &variant.instruments {
                draw.instruments =
                    Some(overrides.apply(draw.instruments.unwrap_or(profile.instruments)));
            }
            draw.odin.extend(variant.odin.iter().map(|(track, spec)| (*track, spec.clone())));
            if let (Some(voicing), Some(base)) = (variant.voicing, &profile.accompaniment) {
                let mut dressed = base.clone();
                dressed.chords.voicing = voicing;
                draw.accompaniment = Some(dressed);
            }
            draw.swing = variant.swing.or(draw.swing);
            draw.registers.extend(variant.register_octaves.iter().map(|(t, o)| (*t, *o)));
            if !variant.comping.is_empty() {
                comping.clone_from(&variant.comping);
            }
            if !variant.percussion.is_empty() {
                percussion.clone_from(&variant.percussion);
            }
            if !variant.bass.is_empty() {
                bass.clone_from(&variant.bass);
            }
            if !variant.harmony.is_empty() {
                harmony.clone_from(&variant.harmony);
            }
            draw.arc = variant.arc.clone().or(draw.arc);
            intensity = variant.intensity.or(intensity);
            density = variant.density.or(density);
            percussion_density = variant.percussion_density.or(percussion_density);
        }
        if intensity.is_some()
            || density.is_some()
            || !comping.is_empty()
            || !percussion.is_empty()
            || !bass.is_empty()
            || !harmony.is_empty()
            || percussion_density.is_some()
        {
            draw.base = Some(SessionBase {
                intensity: intensity.unwrap_or(1.0),
                density: density.unwrap_or(1.0),
                comping,
                percussion,
                bass,
                harmony,
                percussion_density,
                neutral: ArcVariant::default(),
            });
        }
        draw
    }

    /// Valide la section contre le profil (chemins `session.variants[i].champ`).
    pub(crate) fn validate(&self, profile: &StyleProfile) -> Result<(), ProfileError> {
        require(
            self.variants.len() <= MAX_SESSION_VARIANTS,
            "session.variants",
            "au plus 64 variantes",
        )?;
        require(self.arcs.len() <= MAX_SESSION_ARCS, "session.arcs", "au plus 16 arcs nommés")?;
        for (name, arc) in &self.arcs {
            require(!name.is_empty(), "session.arcs", "nom d'arc non vide requis")?;
            arc.validate(profile, &format!("session.arcs.{name}"))?;
        }
        require(
            self.groups().len() <= MAX_SESSION_GROUPS,
            "session.variants",
            "au plus 16 groupes",
        )?;
        let meter = &profile.meter;
        let mut totals: HashMap<&str, u64> = HashMap::new();
        let mut claimed: HashMap<String, &str> = HashMap::new();
        for (v, variant) in self.variants.iter().enumerate() {
            let field = format!("session.variants[{v}]");
            require(!variant.group.is_empty(), format!("{field}.group"), "groupe non vide requis")?;
            require(variant.weight > 0, format!("{field}.weight"), "poids positif requis")?;
            if let Some(updated) = &variant.updated {
                require(
                    is_iso_date(updated),
                    format!("{field}.updated"),
                    "date calendaire au format AAAA-MM-JJ requise",
                )?;
            }
            let total = totals.entry(&variant.group).or_default();
            *total += u64::from(variant.weight);
            require(
                *total <= u64::from(u32::MAX),
                format!("{field}.weight"),
                "somme des poids du groupe trop grande (u32)",
            )?;
            if let Some(tempo) = variant.bpm {
                let (low, high) = match tempo {
                    SessionTempo::Fixed(bpm) => (bpm, bpm),
                    SessionTempo::Range([low, high]) => (low, high),
                };
                require(
                    low.is_finite()
                        && high.is_finite()
                        && low <= high
                        && low >= meter.min_bpm
                        && high <= meter.max_bpm,
                    format!("{field}.bpm"),
                    "tempo (ou plage ordonnée) fini dans meter.min_bpm..max_bpm requis",
                )?;
            }
            if let Some(tonality) = variant.tonality {
                require(tonality.key < 12, format!("{field}.tonality.key"), "attendu 0..11")?;
                require(
                    profile.fixed_tonality.is_some()
                        || profile.reachable_modes().contains(&tonality.mode),
                    format!("{field}.tonality.mode"),
                    "mode inatteignable par le profil (melody.key_modes, dynamics.color, \
                     dynamics.parallel_modes)",
                )?;
            }
            if let Some(instruments) = &variant.instruments {
                instruments.validate(profile, &format!("{field}.instruments"))?;
            }
            for (track, spec) in &variant.odin {
                profile.validate_odin_spec(
                    *track,
                    spec,
                    &format!("{field}.odin.{}", track.name()),
                )?;
            }
            if let Some(voicing) = variant.voicing {
                let Some(accompaniment) = &profile.accompaniment else {
                    return Err(ProfileError::new(
                        format!("{field}.voicing"),
                        "la famille de voicings demande une section accompaniment",
                    ));
                };
                let mut dressed = accompaniment.clone();
                dressed.chords.voicing = voicing;
                dressed
                    .validate_accompaniment(
                        meter.steps_per_bar,
                        meter.steps_per_pulse,
                        profile.harmony.steps_per_chord,
                        &profile.form.parts,
                    )
                    .map_err(|error| {
                        ProfileError::new(
                            format!("{field}.voicing"),
                            format!("famille refusée par le profil : {}", error.message),
                        )
                    })?;
            }
            if let Some(swing) = variant.swing {
                require(
                    swing.is_finite() && (0.5..=0.75).contains(&swing),
                    format!("{field}.swing"),
                    "rapport de swing fini dans 0,5..0,75 requis",
                )?;
            }
            for (track, octaves) in &variant.register_octaves {
                let field = format!("{field}.register_octaves.{}", track.name());
                require(
                    !matches!(track, TrackId::PercussionLow | TrackId::PercussionHigh),
                    &field,
                    "piste mélodique requise (pas la percussion)",
                )?;
                require(
                    (-MAX_REGISTER_OCTAVES..=MAX_REGISTER_OCTAVES).contains(octaves),
                    &field,
                    "décalage de -1 à 1 octave requis",
                )?;
            }
            validate_tags(profile, &field, "comping", &variant.comping)?;
            validate_tags(profile, &field, "percussion", &variant.percussion)?;
            validate_tags(profile, &field, "bass", &variant.bass)?;
            validate_tags(profile, &field, "harmony", &variant.harmony)?;
            if let Some(arc) = &variant.arc {
                require(
                    self.arcs.contains_key(arc),
                    format!("{field}.arc"),
                    "arc inconnu dans session.arcs",
                )?;
            }
            require(
                variant.percussion_density.is_none_or(|level| level <= 2),
                format!("{field}.percussion_density"),
                "niveau de densité dans 0..2 requis",
            )?;
            require(
                variant.clave.is_none() || profile.clave.is_some(),
                format!("{field}.clave"),
                "section [clave] requise",
            )?;
            for (name, value) in [("intensity", variant.intensity), ("density", variant.density)] {
                require(
                    value.is_none_or(|value| value.is_finite() && (0.0..=2.0).contains(&value)),
                    format!("{field}.{name}"),
                    "multiplicateur fini dans 0..2 requis",
                )?;
            }
            let mut seen = HashSet::new();
            for (name, key) in variant.claims() {
                if !seen.insert(key.clone()) {
                    continue;
                }
                if let Some(other) = claimed.insert(key, &variant.group)
                    && other != variant.group
                {
                    return Err(ProfileError::new(
                        format!("{field}.{name}"),
                        format!("déjà réglé par le groupe « {other} » : un champ, un seul groupe"),
                    ));
                }
            }
        }
        self.validate_exposed()?;
        self.validate_when()?;
        Ok(())
    }

    /// Vrai si `variant` est tirable : chaque groupe cité par son `when` a retenu l'un des noms
    /// listés (`retained` : groupe → indice de la variante retenue).
    fn permits(&self, variant: &SessionVariant, retained: &HashMap<&str, usize>) -> bool {
        variant.when.iter().all(|(group, names)| {
            retained
                .get(group.as_str())
                .is_some_and(|&index| names.contains(&self.variants[index].name))
        })
    }

    /// `exposed` : groupes existants, sans doublon, dont chaque variante a un nom non vide et
    /// unique dans le groupe.
    fn validate_exposed(&self) -> Result<(), ProfileError> {
        let groups = self.groups();
        let mut seen = HashSet::new();
        for (e, group) in self.exposed.iter().enumerate() {
            let field = format!("session.exposed[{e}]");
            require(
                groups.contains(&group.as_str()),
                &field,
                "groupe inconnu dans session.variants",
            )?;
            require(seen.insert(group.as_str()), &field, "groupe déjà exposé")?;
            let mut names = HashSet::new();
            for (v, variant) in self.variants.iter().enumerate().filter(|(_, v)| v.group == *group)
            {
                let name = format!("session.variants[{v}].name");
                if variant.name.is_empty() {
                    return Err(ProfileError::new(
                        name,
                        format!("nom requis : le groupe « {group} » est exposé ({field})"),
                    ));
                }
                if !names.insert(variant.name.as_str()) {
                    return Err(ProfileError::new(
                        name,
                        format!(
                            "nom « {} » déjà pris dans le groupe exposé « {group} » ({field})",
                            variant.name
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// `when` : groupes cités qui précèdent, noms existants, et, pour chaque combinaison des
    /// variantes des groupes cités par un groupe (une imposition peut atteindre chacune), au
    /// moins une variante du groupe reste tirable.
    fn validate_when(&self) -> Result<(), ProfileError> {
        let groups = self.groups();
        let rank = |group: &str| groups.iter().position(|g| *g == group);
        for (v, variant) in self.variants.iter().enumerate() {
            let own = rank(&variant.group);
            for (cited, names) in &variant.when {
                let field = format!("session.variants[{v}].when.{cited}");
                let Some(cited_rank) = rank(cited) else {
                    return Err(ProfileError::new(field, "groupe inconnu dans session.variants"));
                };
                require(
                    Some(cited_rank) < own,
                    &field,
                    "le groupe cité doit précéder celui de la variante dans l'ordre d'apparition",
                )?;
                require(!names.is_empty(), &field, "au moins un nom requis")?;
                for name in names {
                    if !self.variants.iter().any(|w| w.group == *cited && w.name == *name) {
                        return Err(ProfileError::new(
                            field,
                            format!("aucune variante « {name} » dans le groupe « {cited} »"),
                        ));
                    }
                }
            }
        }
        for group in &groups {
            let members: Vec<usize> =
                (0..self.variants.len()).filter(|&i| self.variants[i].group == *group).collect();
            let cited: BTreeSet<&str> = members
                .iter()
                .flat_map(|&i| self.variants[i].when.keys().map(String::as_str))
                .collect();
            let Some(&first) = members.iter().find(|&&i| !self.variants[i].when.is_empty()) else {
                continue;
            };
            let field = format!("session.variants[{first}].when");
            let pools: Vec<Vec<usize>> = cited
                .iter()
                .map(|c| {
                    (0..self.variants.len()).filter(|&i| self.variants[i].group == *c).collect()
                })
                .collect();
            let combinations = pools.iter().try_fold(1_usize, |n, pool| n.checked_mul(pool.len()));
            require(
                combinations.is_some_and(|n| n <= MAX_WHEN_COMBINATIONS),
                &field,
                "trop de combinaisons des groupes cités (au plus 1024 par groupe)",
            )?;
            let mut counter = vec![0_usize; pools.len()];
            loop {
                let retained: HashMap<&str, usize> = cited
                    .iter()
                    .zip(&pools)
                    .zip(&counter)
                    .map(|((name, pool), &at)| (*name, pool[at]))
                    .collect();
                if !members.iter().any(|&i| self.permits(&self.variants[i], &retained)) {
                    let state: Vec<String> = cited
                        .iter()
                        .map(|c| format!("{c} = {}", self.variants[retained[c]].name))
                        .collect();
                    return Err(ProfileError::new(
                        field,
                        format!(
                            "aucune variante tirable du groupe « {group} » quand {}",
                            state.join(", ")
                        ),
                    ));
                }
                let mut digit = 0;
                while digit < counter.len() {
                    counter[digit] += 1;
                    if counter[digit] < pools[digit].len() {
                        break;
                    }
                    counter[digit] = 0;
                    digit += 1;
                }
                if digit == counter.len() {
                    break;
                }
            }
        }
        Ok(())
    }
}
