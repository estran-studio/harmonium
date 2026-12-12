//! Profils de style validés : grille, forme et banques, embarqués ou chargés d'un dossier.
use std::{
    collections::{BTreeMap, HashSet},
    fmt,
    path::{Component, Path},
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};

use crate::{
    compose::{
        DegreeChord, Mode, arrangement::Arrangement, cells::CellBank, dynamics::StyleDynamics,
        percussion::PercussionTable, plan::ImposedRole,
    },
    params::{PulseSpec, TimeSignature},
    profile_source::{Mount, locate, one_line, parse},
    timeline::TrackId,
    tuning::{AccompanimentParams, MelodyParams},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileMeta {
    pub id: String,
    pub name: String,
    pub tradition: String,
    pub tags: Vec<String>,
    pub corpus: String,
    /// Noms courts acceptés par `--style` / `style` (ex. `reel`, `gigue`). Uniques parmi les
    /// profils distribués : un nom court désigne toujours un seul style.
    #[serde(default)]
    pub aliases: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileMeter {
    pub time_signature: TimeSignature,
    pub steps_per_bar: usize,
    pub steps_per_unit: usize,
    pub steps_per_pulse: usize,
    pub pulses_per_bar: usize,
    pub default_swing_ratio: f32,
    pub default_bpm: f32,
    pub min_bpm: f32,
    pub max_bpm: f32,
}
impl ProfileMeter {
    pub const fn pulse_spec(&self) -> PulseSpec {
        PulseSpec {
            steps_per_pulse: self.steps_per_pulse as u8,
            pulses_per_bar: self.pulses_per_bar as u8,
        }
    }
}
/// Rôle fixe historique ou opération/tirage décrit dans le profil.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum ProfileRole {
    Choice {
        choose: Vec<WeightedRole>,
    },
    Sequence {
        #[serde(rename = "SequenceOf")]
        sequence: SequenceRole,
    },
    CrossPart {
        #[serde(rename = "CopyOfPart")]
        source: PartReference,
    },
    Fixed(ImposedRole),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightedRole {
    pub role: ProfileRole,
    pub weight: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DegreeShift {
    pub degrees: i8,
    pub weight: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceRole {
    pub bar: u8,
    pub shift: Vec<DegreeShift>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartReference {
    pub part: String,
    pub bar: u8,
}
impl From<ImposedRole> for ProfileRole {
    fn from(role: ImposedRole) -> Self {
        Self::Fixed(role)
    }
}
impl ProfileRole {
    pub fn fixed(&self) -> Option<ImposedRole> {
        match self {
            Self::Fixed(role) => Some(*role),
            _ => None,
        }
    }
    /// Vrai si le rôle peut tirer une cellule de `role` : rôle imposé, ou rôle libre de
    /// poids positif (`free` : [`crate::MelodyParams::free_role_weights`]).
    fn needs_cell_role(
        &self,
        role: crate::compose::CellRole,
        free: &[(crate::compose::CellRole, u32)],
    ) -> bool {
        match self {
            Self::Fixed(fixed) => {
                fixed.forced_cell_role() == Some(role)
                    || (fixed.draws_free_cell() && free.iter().any(|&(r, w)| r == role && w > 0))
            }
            Self::Choice { choose } => choose.iter().any(|c| c.role.needs_cell_role(role, free)),
            _ => false,
        }
    }
    fn draws_free_cell(&self) -> bool {
        match self {
            Self::Fixed(fixed) => fixed.draws_free_cell(),
            Self::Choice { choose } => choose.iter().any(|c| c.role.draws_free_cell()),
            _ => false,
        }
    }
    fn uses_varied_end(&self) -> bool {
        match self {
            Self::Fixed(ImposedRole::VariedEndOf(_)) => true,
            Self::Choice { choose } => choose.iter().any(|c| c.role.uses_varied_end()),
            _ => false,
        }
    }
    pub(crate) fn draw(
        &self,
        form: &ProfileForm,
        rng: &mut dyn crate::algo::RngCore,
    ) -> ImposedRole {
        match self {
            Self::Fixed(role) => *role,
            Self::Choice { choose } => {
                let index = draw_weight(choose.iter().map(|c| c.weight), rng);
                choose[index].role.draw(form, rng)
            }
            Self::Sequence { sequence } => {
                let index = draw_weight(sequence.shift.iter().map(|s| s.weight), rng);
                ImposedRole::SequenceOf { bar: sequence.bar, shift: sequence.shift[index].degrees }
            }
            Self::CrossPart { source } => ImposedRole::CopyOfPart {
                part: form.parts.iter().position(|p| p.name == source.part).unwrap_or(0),
                bar: source.bar,
            },
        }
    }
    fn validate(
        &self,
        form: &ProfileForm,
        part: usize,
        bar: usize,
        field: &str,
    ) -> Result<(), ProfileError> {
        let previous = |source: u8| {
            check(
                source > 0 && usize::from(source) <= bar,
                field,
                "référence antérieure 1-based requise",
            )
        };
        match self {
            Self::Choice { choose } => {
                check(!choose.is_empty() && choose.len() <= 64, field, "1..64 choix requis")?;
                check_weights(choose.iter().map(|c| c.weight), field)?;
                for (index, choice) in choose.iter().enumerate() {
                    check(
                        !matches!(choice.role, Self::Choice { .. }),
                        field,
                        "choix imbriqués interdits",
                    )?;
                    choice.role.validate(
                        form,
                        part,
                        bar,
                        &format!("{field}.choose[{index}].role"),
                    )?;
                }
                Ok(())
            }
            Self::Sequence { sequence } => {
                previous(sequence.bar)?;
                check(
                    !sequence.shift.is_empty() && sequence.shift.len() <= 64,
                    field,
                    "1..64 décalages requis",
                )?;
                check(
                    sequence.shift.iter().all(|s| (-14..=14).contains(&s.degrees)),
                    field,
                    "décalage attendu -14..14",
                )?;
                check_weights(sequence.shift.iter().map(|s| s.weight), field)
            }
            Self::CrossPart { source } => check(
                form.parts[..part].iter().enumerate().any(|(index, p)| {
                    p.name == source.part
                        && source.bar > 0
                        && usize::from(source.bar) <= p.roles.len()
                        && form.sequence.iter().position(|&p| p == index)
                            < form.sequence.iter().position(|&p| p == part)
                }),
                field,
                "partie antérieure et mesure existante requises",
            ),
            Self::Fixed(ImposedRole::CopyOf(source) | ImposedRole::VariedEndOf(source)) => {
                previous(*source)
            }
            Self::Fixed(ImposedRole::SequenceOf { .. } | ImposedRole::CopyOfPart { .. }) => Err(
                ProfileError::new(field, "opération de motif attendue avec poids ou nom de partie"),
            ),
            Self::Fixed(_) => Ok(()),
        }
    }
}
fn check(ok: bool, field: &str, message: &str) -> Result<(), ProfileError> {
    if ok { Ok(()) } else { Err(ProfileError::new(field, message)) }
}
fn check_weights(mut weights: impl Iterator<Item = u32>, field: &str) -> Result<(), ProfileError> {
    let total = weights.try_fold(0u32, |sum, weight| sum.checked_add(weight));
    check(total.is_some_and(|total| total > 0), field, "somme des poids positive dans u32 requise")
}
fn draw_weight(
    weights: impl Iterator<Item = u32> + Clone,
    rng: &mut dyn crate::algo::RngCore,
) -> usize {
    let total: u32 = weights.clone().sum();
    let mut pick = rng.next_range_u64(0..u64::from(total)) as u32;
    for (index, weight) in weights.enumerate() {
        if pick < weight {
            return index;
        }
        pick -= weight;
    }
    unreachable!("validated positive weights")
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleResolution {
    #[default]
    PerTune,
    PerPass,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariationOperation {
    VariedEnd,
    RepeatedNotes,
    Octave,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RhythmPattern {
    pub durations: Vec<usize>,
    pub weight: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionRhythm {
    pub bar: usize,
    pub patterns: Vec<RhythmPattern>,
}
fn default_true() -> bool {
    true
}
fn default_opening_retries() -> usize {
    8
}
fn default_contour_window() -> f32 {
    4.0
}
fn default_register_tolerance() -> f32 {
    6.0
}
fn default_leap() -> i8 {
    4
}
fn default_variation_operations() -> Vec<VariationOperation> {
    vec![
        VariationOperation::VariedEnd,
        VariationOperation::RepeatedNotes,
        VariationOperation::Octave,
    ]
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilePart {
    pub name: String,
    pub roles: Vec<ProfileRole>,
    pub melody_center_offset: i8,
    /// Pistes tues sur cette partie (ex. pont sans batterie ni basse) : lues
    /// par la même porte que l'arrangement et la densité (`track_active`).
    /// Omission : aucune sourdine. Un nom inconnu est refusé au chargement,
    /// un doublon à la validation.
    #[serde(default)]
    pub tracks_off: Vec<TrackId>,
    /// Variante de la dernière mesure, jouée à la dernière reprise de la partie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_ending: Option<ProfileRole>,
    /// Frontières explicites 1-based ; vide : frontières portées par les rôles cadentiels.
    #[serde(default)]
    pub phrase_ends: Vec<usize>,
    #[serde(default = "default_true")]
    pub link_previous: bool,
    #[serde(default)]
    pub rhythm: Vec<PositionRhythm>,
    /// Mesures sans aucun ornement (cadences). Omission : protéger la dernière mesure si son
    /// rôle est cadentiel ; [] : aucune protection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ornament_protected_bars: Option<Vec<usize>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileForm {
    pub parts: Vec<ProfilePart>,
    pub sequence: Vec<usize>,
    #[serde(default)]
    pub resolve: RoleResolution,
    #[serde(default)]
    pub repeat_variation: f32,
    #[serde(default)]
    pub tour_variation: f32,
    #[serde(default = "default_variation_operations")]
    pub variation_operations: Vec<VariationOperation>,
    #[serde(default = "default_true")]
    pub avoid_adjacent: bool,
    #[serde(default = "default_opening_retries")]
    pub opening_retries: usize,
    #[serde(default = "default_contour_window")]
    pub contour_window_semitones: f32,
    #[serde(default = "default_register_tolerance")]
    pub register_tolerance_semitones: f32,
    #[serde(default = "default_leap")]
    pub max_leap_degrees: i8,
    #[serde(default = "default_true")]
    pub close_part_loop: bool,
    #[serde(default = "default_half")]
    pub varied_end_keep: f32,
    #[serde(default = "default_two_units")]
    pub cadence_min_units: usize,
    #[serde(default = "default_half")]
    pub cadence_search_from: f32,
}
impl ProfileForm {
    pub(crate) fn varied_end_split(&self, units: usize) -> usize {
        ((units as f32 * self.varied_end_keep) as usize).clamp(1, units.saturating_sub(1).max(1))
    }
    pub(crate) fn expanded_material(&self) -> bool {
        self.resolve == RoleResolution::PerPass
            || self.repeat_variation > 0.0
            || self.tour_variation > 0.0
    }
    pub(crate) fn phrase_end(&self, part: usize, offset: usize, role: ImposedRole) -> bool {
        let ends = &self.parts[part].phrase_ends;
        if ends.is_empty() { role.is_cadential() } else { ends.contains(&(offset + 1)) }
    }
    pub fn bars_per_tour(&self) -> usize {
        self.sequence.iter().map(|&p| self.parts[p].roles.len()).sum()
    }
    pub fn unique_bars(&self) -> usize {
        self.parts.iter().map(|p| p.roles.len()).sum()
    }
    /// Partie, passe (1-based), mesure (0-based) pour une mesure de tour.
    pub fn position(&self, bar: usize) -> (usize, usize, usize) {
        let mut remaining = bar % self.bars_per_tour();
        for (index, &part) in self.sequence.iter().enumerate() {
            if remaining < self.parts[part].roles.len() {
                let pass = self.sequence[..=index].iter().filter(|&&p| p == part).count();
                return (part, pass, remaining);
            }
            remaining -= self.parts[part].roles.len();
        }
        unreachable!("validated nonempty form")
    }
    pub fn unique_offset(&self, part: usize) -> usize {
        self.parts[..part].iter().map(|p| p.roles.len()).sum()
    }
    /// Vrai si `track` est tue sur la partie `part` (`tracks_off`). Hors bornes :
    /// faux (position d'intro, sans partie).
    pub fn part_mutes(&self, part: usize, track: TrackId) -> bool {
        self.parts.get(part).is_some_and(|p| p.tracks_off.contains(&track))
    }
}
fn default_half() -> f32 {
    0.5
}
fn default_two_units() -> usize {
    2
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyModeWeight {
    pub key: u8,
    pub mode: Mode,
    pub weight: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileMelody {
    pub cell_units: usize,
    pub cells: CellBank,
    pub params: MelodyParams,
    pub key_modes: Vec<KeyModeWeight>,
    pub strong_units: Vec<usize>,
    pub weak_units: Vec<usize>,
    /// Bornes de difficulté de la mélodie (`[melody.difficulty]`). Absent : aucune borne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<crate::compose::MelodyDifficulty>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeChords {
    pub mode: Mode,
    pub chords: Vec<DegreeChord>,
}
/// Harmonie d'une partie ; les racines numériques suivent le mode actif.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HarmonyPart {
    /// Fondamentale tenue. `weight` et `alternatives` : autres pédales tirées une fois par
    /// partie et par air (la pédale écrite ici est la première alternative).
    Pedal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        semitones: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        neighbor_semitones: Option<u8>,
        #[serde(default = "default_loop_weight", skip_serializing_if = "is_unit_weight")]
        weight: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        alternatives: Vec<PedalAlternative>,
    },
    /// Boucles d'accords écrites (`loops`) et/ou générées par contraintes (`generated`) : une
    /// seule alternative est tirée par partie et par air, puis répétée.
    ChordLoop {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        loops: Vec<ChordLoop>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        generated: Vec<GeneratedLoop>,
    },
}
impl HarmonyPart {
    /// Étiquettes des boucles de la partie (une pédale n'en porte pas).
    pub fn loop_tags(&self) -> impl Iterator<Item = &str> {
        let (loops, generated) = match self {
            Self::ChordLoop { loops, generated } => (loops.as_slice(), generated.as_slice()),
            Self::Pedal { .. } => (&[][..], &[][..]),
        };
        loops
            .iter()
            .filter_map(|alternative| alternative.tag.as_deref())
            .chain(generated.iter().filter_map(|alternative| alternative.tag.as_deref()))
    }
}
/// Pédale alternative d'une partie `pedal`, pondérée comme une boucle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedalAlternative {
    #[serde(default = "default_loop_weight")]
    pub weight: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semitones: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neighbor_semitones: Option<u8>,
}
/// Alternative harmonique pondérée couvrant exactement une partie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChordLoop {
    #[serde(default = "default_loop_weight")]
    pub weight: u32,
    /// Modes où la boucle concourt (celui de l'air, tiré ou non) ; vide : tous. Si aucune
    /// alternative de la partie ne convient au mode, toutes concourent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<Mode>,
    /// Étiquette de la boucle : une variante de session ou un chorus d'arc qui déclare
    /// `harmony = [{ tag, weight }]` restreint le tirage de la partie aux boucles qui portent
    /// une des étiquettes données (voir [`TagWeight`](crate::compose::TagWeight)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    pub chords: Vec<LoopChord>,
}
fn default_loop_weight() -> u32 {
    1
}
fn is_unit_weight(weight: &u32) -> bool {
    *weight == 1
}
/// Boucle d'accords générée par contraintes : tirée une fois par partie et par graine, puis
/// répétée jusqu'à la fin de la partie. Les accords sont relatifs à la tonique.
///
/// ```toml
/// { count = 4, qualities = ["m"], motion = { kind = "chromatic" }, pedal = 0 }
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneratedLoop {
    #[serde(default = "default_loop_weight")]
    pub weight: u32,
    /// Modes où la boucle concourt ; vide : tous (voir [`ChordLoop::modes`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<Mode>,
    /// Étiquette de la boucle (voir [`ChordLoop::tag`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Longueur de la boucle en mesures, diviseur de la longueur de la partie (omise : la
    /// partie entière, sans répétition).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bars: Option<usize>,
    /// Nombre d'accords de la boucle ; les créneaux de `steps_per_chord` sont répartis aussi
    /// également que possible (les premiers accords reçoivent le reste).
    pub count: usize,
    /// Qualités permises (texte de suffixe), tirées uniformément pour chaque accord.
    pub qualities: Vec<crate::theory::quality::Quality>,
    /// Mouvement de la fondamentale d'un accord au suivant.
    pub motion: RootMotion,
    /// Fondamentale du premier accord, demi-tons au-dessus de la tonique (omise : la tonique).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<u8>,
    /// Pédale de basse : demi-tons au-dessus de la tonique, basse de tous les accords.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pedal: Option<u8>,
    /// Rapport des notes des accords (basse comprise) à la gamme du mode actif.
    #[serde(default, skip_serializing_if = "KeyFit::is_free")]
    pub key_fit: KeyFit,
}
/// Mouvement permis de la fondamentale entre deux accords consécutifs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RootMotion {
    /// Un demi-ton.
    Chromatic {
        #[serde(default, skip_serializing_if = "MotionDirection::is_either")]
        direction: MotionDirection,
    },
    /// Une quinte juste (montante : +7 demi-tons, descendante : −7).
    Fifths {
        #[serde(default, skip_serializing_if = "MotionDirection::is_either")]
        direction: MotionDirection,
    },
    /// Une note de la gamme du mode actif (la fondamentale est ramenée dans la gamme si elle
    /// n'y est pas).
    ScaleSteps {
        #[serde(default, skip_serializing_if = "MotionDirection::is_either")]
        direction: MotionDirection,
    },
    /// Intervalles permis, pondérés (demi-tons signés, `-11..=11` ; 0 répète la fondamentale).
    Intervals { intervals: Vec<WeightedInterval> },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionDirection {
    #[default]
    Either,
    Up,
    Down,
}
impl MotionDirection {
    fn is_either(&self) -> bool {
        *self == Self::Either
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightedInterval {
    pub semitones: i8,
    #[serde(default = "default_loop_weight")]
    pub weight: u32,
}
/// Accords communs avec la tonalité ou non.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyFit {
    /// Aucune contrainte.
    #[default]
    Free,
    /// Toutes les notes de l'accord (basse comprise) appartiennent à la gamme du mode.
    Within,
    /// Au moins une note de l'accord (basse comprise) sort de la gamme du mode.
    Outside,
}
impl KeyFit {
    fn is_free(&self) -> bool {
        *self == Self::Free
    }
}
/// Accord d'une boucle, relatif à la tonique : `{ semitones = 7, quality = "7b9", bass = 11 }`.
///
/// `quality` est un suffixe de symbole (`""`, `"m"`, `"m7"`, `"7b9"`, `"7alt"`…, voir
/// `theory::quality`) ; `bass` est une basse d'accord slash, en demi-tons au-dessus de la
/// tonique ; `steps` est la durée en pas de la grille, multiple de `steps_per_chord`
/// (omise : un créneau).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopChord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semitones: Option<u8>,
    pub quality: crate::theory::quality::Quality,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bass: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<usize>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileHarmony {
    pub model: String,
    pub steps_per_chord: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<ModeChords>,
    /// Règles et poids du modèle de réécriture ; les autres modèles ne les consultent pas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<crate::models::rewrite::RewriteRule>,
    #[serde(default)]
    pub max_recursion: u8,
    #[serde(default)]
    pub scale_guidance: bool,
    /// Nombre de tirages harmoniques distincts qui se suivent d'un chorus à l'autre (`1..=16`) :
    /// le chorus `n` joue le tirage `n mod tour_variants` (le premier est celui de l'air, les
    /// autres tirent leurs boucles, pédales et boucles générées avec une graine dérivée).
    /// Par défaut 1 : une seule harmonie, répétée à chaque chorus. Modèle `loop` seulement.
    #[serde(default = "default_tour_variants", skip_serializing_if = "is_one")]
    pub tour_variants: u8,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, HarmonyPart>,
}
const fn default_tour_variants() -> u8 {
    1
}
fn is_one(value: &u8) -> bool {
    *value == 1
}
impl ProfileHarmony {
    /// Étiquettes portées par les boucles écrites et générées de toutes les parties.
    pub fn loop_tags(&self) -> impl Iterator<Item = &str> {
        self.parts.values().flat_map(HarmonyPart::loop_tags)
    }

    /// Une alternative unique ne requiert aucune graine ni aucun tirage.
    #[must_use]
    pub fn has_alternatives(&self) -> bool {
        self.parts.values().any(|part| match part {
            HarmonyPart::ChordLoop { loops, generated } => loops.len() + generated.len() > 1,
            HarmonyPart::Pedal { alternatives, .. } => !alternatives.is_empty(),
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileInstruments {
    pub melody_program: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub countermelody_program: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chords_program: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bass_program: Option<u8>,
    pub percussion_bank: u16,
    pub percussion_program: u8,
}
impl ProfileInstruments {
    pub const fn program(&self, track: TrackId) -> Option<u8> {
        match track {
            TrackId::Melody => Some(self.melody_program),
            TrackId::Countermelody => self.countermelody_program,
            TrackId::Chords => self.chords_program,
            TrackId::Bass => self.bass_program,
            TrackId::PercussionLow | TrackId::PercussionHigh => Some(self.percussion_program),
        }
    }
}

/// Tonique et mode imposés à tous les airs, indépendamment de la valence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedTonality {
    /// Classe de hauteur MIDI, de 0 (do) à 11 (si).
    pub key: u8,
    pub mode: Mode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleProfile {
    pub meta: ProfileMeta,
    pub meter: ProfileMeter,
    /// Présent : remplace les distributions de tonalité et désactive les bascules de mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed_tonality: Option<FixedTonality>,
    pub form: ProfileForm,
    pub melody: ProfileMelody,
    pub harmony: ProfileHarmony,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accompaniment: Option<AccompanimentParams>,
    pub percussion: PercussionTable,
    pub instruments: ProfileInstruments,
    /// Zones Odin par piste (`[[odin.<Piste>.zones]]`) : presets fournis par
    /// l'hôte, niveaux et morphing par les 4 émotions. Vide par défaut : tout
    /// joue SoundFont. Le programme SoundFont reste toujours requis (repli).
    #[serde(default)]
    pub odin: std::collections::BTreeMap<TrackId, crate::odin::OdinTrackSpec>,
    pub arrangement: Arrangement,
    pub dynamics: StyleDynamics,
    #[serde(default)]
    pub mix: crate::mix::ProfileMix,
    #[serde(default)]
    pub performance: crate::performance::Performance,
    #[serde(default)]
    pub ornaments: crate::ornaments::Ornaments,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heterophony: Option<crate::heterophony::Heterophony>,
    /// Forme longue : tonalités, raccords, clôture, rampe et mémoire d'airs (`set.toml`).
    #[serde(default)]
    pub set: crate::compose::set::ProfileSet,
    /// Arc sur plusieurs chorus (`[arc]`, ou `arc.toml` via `[files]`) : intensité, densité, feel
    /// de basse, comping, batterie, breaks et retombée varient d'un chorus à l'autre. Absent :
    /// tous les chorus se jouent pareil.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arc: Option<crate::compose::ChorusArc>,
    /// Habillage par graine (`[session]`, ou `session.toml` via `[files]`) : variantes pondérées
    /// tirées une fois par graine de session, qui surchargent des réglages globaux nommés, et
    /// arcs nommés qu'elles peuvent choisir. Absent : la graine ne change pas l'habillage.
    #[serde(default, skip_serializing_if = "crate::compose::ProfileSession::is_empty")]
    pub session: crate::compose::ProfileSession,
    /// Swing selon le tempo, par piste (`[swing]`, ou `swing.toml` via `[files]`) : le rapport
    /// de chaque piste suit une courbe tempo → rapport mesurée ; la piste de référence fixe celui
    /// de la grille. Absent : un seul rapport (`meter.default_swing_ratio`) pour toutes les pistes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<crate::swing::SwingByTempo>,
    /// Clave (`[clave]`) : cycle de deux mesures, 3-2, 2-3 ou tiré par air, qui contraint le
    /// début des phrases de comping et de batterie portant `clave = "three"` ou `"two"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clave: Option<crate::compose::Clave>,
}
impl StyleProfile {
    /// Vrai si la ligne mélodique se compose mesure par mesure sur tous les tours (reprises
    /// variées, rôles tirés à chaque passe, ou difficulté bornée) plutôt que par cellules
    /// distinctes répétées.
    pub(crate) fn expanded_material(&self) -> bool {
        self.form.expanded_material() || self.melody.difficulty.is_some()
    }
    /// Vrai si le profil déclare et active la piste (non nulle, modèle harmonique cohérent).
    pub fn has_track(&self, track: TrackId) -> bool {
        match track {
            TrackId::Melody => self.arrangement.has_track(TrackId::Melody),
            TrackId::Countermelody => {
                self.heterophony.is_some()
                    && self.instruments.countermelody_program.is_some()
                    && self.arrangement.has_track(track)
            }
            TrackId::Chords => {
                self.harmony.model != "none"
                    && self.instruments.chords_program.is_some()
                    && self.arrangement.has_track(TrackId::Chords)
            }
            TrackId::Bass => {
                self.harmony.model != "none"
                    && self.instruments.bass_program.is_some()
                    && self.arrangement.has_track(TrackId::Bass)
            }
            TrackId::PercussionLow => self.arrangement.has_track(TrackId::PercussionLow),
            TrackId::PercussionHigh => self.arrangement.has_track(TrackId::PercussionHigh),
        }
    }
}
/// Erreur de profil : chemin du champ fautif, message, et fichier source avec la ligne de la
/// valeur quand elles sont connus. Les profils lus par [`StyleProfile::load`] ou
/// [`StyleProfile::from_files`] situent leurs erreurs ; un profil construit en mémoire ou lu
/// par [`StyleProfile::from_toml`] ne porte que le chemin du champ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileError {
    /// Chemin du champ (`melody.cells.cells[2].notes`) ; vide pour une erreur de syntaxe TOML.
    pub field: String,
    pub message: String,
    /// Nom du fichier qui porte le champ (`profile.toml`, `cells.toml`…), relatif au profil.
    pub file: Option<String>,
    /// Ligne (base 1) de la valeur fautive dans `file`.
    pub line: Option<usize>,
    /// Colonne (base 1, en caractères), connue pour les erreurs de syntaxe seulement.
    pub column: Option<usize>,
}
impl ProfileError {
    pub(crate) fn new(field: impl Into<String>, message: impl ToString) -> Self {
        Self {
            field: field.into(),
            message: message.to_string(),
            file: None,
            line: None,
            column: None,
        }
    }
    fn in_file(file: impl Into<String>, message: impl ToString) -> Self {
        Self { file: Some(file.into()), ..Self::new("", message) }
    }
}
/// Format : `fichier:ligne: champ: message`, sans les parties inconnues.
impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}")?;
            if let Some(line) = self.line {
                write!(f, ":{line}")?;
            }
            f.write_str(": ")?;
        }
        if !self.field.is_empty() {
            write!(f, "{}: ", self.field)?;
        }
        f.write_str(&self.message)
    }
}
impl std::error::Error for ProfileError {}

/// Fichiers d'origine de chaque profil distribué (`profile.toml` puis ses banques), générés
/// par `build.rs` : `[(nom relatif, contenu)]`, `reel_quebecois` d'abord.
///
/// Un `static` et non un `const` : un `const` est recopié à chaque usage (ici trois), ce qui
/// triplait les profils dans le binaire (+5,8 Mio de wasm, au-delà des 25 Mio de Cloudflare Pages).
static DISTRIBUTED_FILES: &[&[(&str, &str)]] =
    include!(concat!(env!("OUT_DIR"), "/distributed_profiles.rs"));

/// Nom du fichier racine d'un profil.
const PROFILE_FILE: &str = "profile.toml";

impl Default for StyleProfile {
    fn default() -> Self {
        Self::builtin().clone()
    }
}
impl StyleProfile {
    /// Fichiers d'origine des profils distribués, tels qu'ils sont dans `profiles/<id>/` :
    /// `profile.toml` puis chaque banque de son `[files]`, avec commentaires. Même ordre que
    /// [`Self::distributed`] ; chaque entrée se relit avec [`Self::from_files`].
    pub fn distributed_files() -> &'static [&'static [(&'static str, &'static str)]] {
        DISTRIBUTED_FILES
    }
    /// Profils distribués embarqués avec le moteur, décodés de [`Self::distributed_files`] par
    /// le même décodeur que [`Self::load`].
    pub fn distributed() -> &'static [Self] {
        static PROFILES: LazyLock<Vec<StyleProfile>> = LazyLock::new(|| {
            DISTRIBUTED_FILES
                .iter()
                .map(|files| {
                    StyleProfile::from_files(files.iter().copied()).unwrap_or_else(|error| {
                        // Données embarquées à la compilation : l'échec est un défaut du dépôt,
                        // que les tests de profils révèlent.
                        #[allow(clippy::panic)]
                        {
                            panic!("profil distribué invalide : {error}")
                        }
                    })
                })
                .collect()
        });
        &PROFILES
    }
    /// Profil embarqué partagé ; aucun accès au disque ni copie de banque.
    pub fn builtin() -> &'static Self {
        &Self::distributed()[0]
    }
    /// Résolution d'un profil distribué par identifiant exact, puis par alias déclaré dans
    /// `[meta] aliases`. Pas de déduction par préfixe ni par tag : avec plusieurs traditions,
    /// un nom court comme `gigue` serait ambigu.
    pub fn named(id: &str) -> Result<Self, ProfileError> {
        let distributed = Self::distributed();
        distributed
            .iter()
            .find(|p| p.meta.id.eq_ignore_ascii_case(id))
            .or_else(|| {
                distributed
                    .iter()
                    .find(|p| p.meta.aliases.iter().any(|a| a.eq_ignore_ascii_case(id)))
            })
            .cloned()
            .ok_or_else(|| ProfileError::new("meta.id", format!("profil inconnu : {id}")))
    }
    /// Lit un profil sur disque : le dossier du profil, ou le chemin de son `profile.toml`.
    /// Les banques de `[files]` se lisent relativement au dossier du fichier racine.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProfileError> {
        let path = path.as_ref();
        let file = if path.is_dir() { path.join(PROFILE_FILE) } else { path.to_path_buf() };
        let dir = file.parent().unwrap_or(Path::new(""));
        let name = file.file_name().map_or(PROFILE_FILE.into(), |n| n.to_string_lossy());
        let text = std::fs::read_to_string(&file)
            .map_err(|e| ProfileError::in_file(file.display().to_string(), e))?;
        Self::decode(&name, &text, &|relative| {
            std::fs::read_to_string(dir.join(relative)).map_err(|e| e.to_string())
        })
    }
    /// Lit un profil multi-fichiers en mémoire : `(nom relatif, contenu)` pour `profile.toml`
    /// et chaque fichier que son `[files]` référence, avec les noms qu'il y emploie. Même
    /// décodage et mêmes erreurs (fichier, ligne) que [`Self::load`] ; sert aux profils
    /// embarqués et à l'atelier web, sans accès au disque.
    pub fn from_files<K: AsRef<str>, V: AsRef<str>>(
        files: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self, ProfileError> {
        let files: Vec<(K, V)> = files.into_iter().collect();
        let find = |name: &str| {
            files.iter().find(|(key, _)| key.as_ref() == name).map(|(_, text)| text.as_ref())
        };
        let root = find(PROFILE_FILE)
            .ok_or_else(|| ProfileError::in_file(PROFILE_FILE, "fichier racine absent"))?;
        Self::decode(PROFILE_FILE, root, &|relative| {
            find(relative).map(str::to_owned).ok_or_else(|| "fichier absent".to_owned())
        })
    }
    /// Lecture d'un profil autonome (banques inline, sans accès au disque).
    pub fn from_toml(text: &str) -> Result<Self, ProfileError> {
        Self::decode(PROFILE_FILE, text, &|_| {
            Err("référence externe : utiliser load(dossier)".into())
        })
    }
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
    /// Décodeur unique : `profile.toml` (`root_text`, nommé `root_name`) plus les banques que
    /// `fetch` livre par nom relatif. Les erreurs sont situées dans leur fichier source.
    fn decode(
        root_name: &str,
        root_text: &str,
        fetch: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Self, ProfileError> {
        let mut mounts =
            vec![Mount { at: "", as_path: "", file: root_name.to_owned(), text: root_text.into() }];
        Self::assemble(&mut mounts, fetch).map_err(|error| locate(&mounts, error))
    }
    /// Fusionne les banques dans l'arbre du profil, désérialise puis valide.
    fn assemble(
        mounts: &mut Vec<Mount<'_>>,
        fetch: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Self, ProfileError> {
        let mut root = parse(&mounts[0])?;
        let files = root.as_table_mut().and_then(|t| t.remove("files"));
        if let Some(files) = files {
            let files =
                files.as_table().ok_or_else(|| ProfileError::new("files", "table attendue"))?;
            for (key, filename) in files {
                let target = match key.as_str() {
                    "cells" => "melody.cells",
                    "percussion" => "percussion",
                    "arrangement" => "arrangement",
                    "dynamics" => "dynamics",
                    "set" => "set",
                    "arc" => "arc",
                    "session" => "session",
                    "swing" => "swing",
                    _ => return Err(ProfileError::new(format!("files.{key}"), "banque inconnue")),
                };
                let name = filename
                    .as_str()
                    .ok_or_else(|| ProfileError::new(format!("files.{key}"), "chemin attendu"))?;
                if Path::new(name).components().any(|c| !matches!(c, Component::Normal(_))) {
                    return Err(ProfileError::new(
                        format!("files.{key}"),
                        "chemin relatif sans .. requis",
                    ));
                }
                let contents =
                    fetch(name).map_err(|e| ProfileError::new(format!("files.{key}"), e))?;
                mounts.push(Mount {
                    at: target,
                    as_path: "",
                    file: name.to_owned(),
                    text: contents.into(),
                });
                let value = parse(&mounts[mounts.len() - 1])?;
                if target == "melody.cells" {
                    root.get_mut("melody")
                        .and_then(toml::Value::as_table_mut)
                        .ok_or_else(|| ProfileError::new("melody", "table requise"))?
                        .insert("cells".into(), value);
                } else {
                    root.as_table_mut()
                        .ok_or_else(|| ProfileError::new(PROFILE_FILE, "table requise"))?
                        .insert(target.to_string(), value);
                }
            }
        }
        if let Some(intro) = root.as_table_mut().and_then(|table| table.remove("intro")) {
            let arrangement = root
                .get_mut("arrangement")
                .and_then(toml::Value::as_table_mut)
                .ok_or_else(|| ProfileError::new("intro", "section arrangement requise"))?;
            if arrangement.insert("intro".into(), intro).is_some() {
                return Err(ProfileError::new("intro", "déjà défini dans arrangement.intro"));
            }
            let (file, text) = (mounts[0].file.clone(), mounts[0].text.clone());
            mounts.push(Mount { at: "arrangement.intro", as_path: "intro", file, text });
        }
        let profile: Self = serde_path_to_error::deserialize(root)
            .map_err(|e| ProfileError::new(e.path().to_string(), one_line(e.inner().message())))?;
        profile.validate()?;
        Ok(profile)
    }
    /// Modes atteignables : seul le mode fixé avec verrou ; sans verrou, les modes de
    /// `melody.key_modes` et `dynamics.color`, fermés par les bascules parallèles.
    #[must_use]
    pub fn reachable_modes(&self) -> std::collections::HashSet<Mode> {
        let mut reachable = std::collections::HashSet::new();
        if let Some(fixed) = self.fixed_tonality {
            reachable.insert(fixed.mode);
        } else {
            reachable.extend(self.melody.key_modes.iter().map(|k| k.mode));
            reachable.extend(self.dynamics.color.iter().map(|c| c.mode));
            loop {
                let mut fringe = Vec::new();
                for row in &self.dynamics.parallel_modes {
                    if reachable.contains(&row.bright) {
                        fringe.push(row.dark);
                    }
                    if reachable.contains(&row.dark) {
                        fringe.push(row.bright);
                    }
                }
                if fringe.iter().all(|mode| reachable.contains(mode)) {
                    break;
                }
                reachable.extend(fringe);
            }
        }
        reachable
    }
    pub fn validate(&self) -> Result<(), ProfileError> {
        if let Some(fixed) = self.fixed_tonality {
            check(fixed.key < 12, "fixed_tonality.key", "attendu 0..11")?;
        }
        self.mix.validate()?;
        self.performance.validate(self.meter.steps_per_bar)?;
        self.ornaments.validate()?;
        if let Some(h) = &self.heterophony {
            h.validate()?;
            check(
                self.instruments.countermelody_program.is_some(),
                "instruments.countermelody_program",
                "programme requis avec heterophony",
            )?;
            check(
                self.arrangement.has_track(TrackId::Countermelody),
                "arrangement.entries.Countermelody",
                "entrée requise avec heterophony",
            )?;
            check(
                self.has_track(TrackId::Melody),
                "arrangement.entries.Melody",
                "heterophony lit la piste Melody : entrée requise",
            )?;
        }
        self.set.validate()?;
        if let Some(ceiling) = self.set.ramp.as_ref().and_then(|ramp| ramp.ceiling_bpm) {
            check(
                ceiling >= self.meter.min_bpm,
                "set.ramp.ceiling_bpm",
                "plafond inférieur à meter.min_bpm",
            )?;
        }
        check(
            !self.meta.id.is_empty()
                && self
                    .meta
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'),
            "meta.id",
            "identifiant ASCII minuscule requis",
        )?;
        for (name, value) in [
            ("name", &self.meta.name),
            ("tradition", &self.meta.tradition),
            ("corpus", &self.meta.corpus),
        ] {
            check(!value.trim().is_empty(), &format!("meta.{name}"), "texte non vide requis")?;
        }
        let m = &self.meter;
        check(
            (1..=64).contains(&m.time_signature.numerator)
                && m.time_signature.denominator <= 64
                && m.time_signature.denominator.is_power_of_two(),
            "meter.time_signature",
            "signature positive, dénominateur puissance de deux",
        )?;
        check((1..=4096).contains(&m.steps_per_bar), "meter.steps_per_bar", "attendu 1..4096")?;
        check(
            m.steps_per_unit > 0 && m.steps_per_unit <= m.steps_per_bar,
            "meter.steps_per_unit",
            "unité positive dans la mesure",
        )?;
        check(
            m.steps_per_pulse.checked_mul(m.pulses_per_bar) == Some(m.steps_per_bar)
                && m.steps_per_pulse > 0
                && m.steps_per_pulse <= 255
                && m.pulses_per_bar <= 255,
            "meter.steps_per_pulse",
            "pulse × nombre de pulses doit égaler steps_per_bar",
        )?;
        check(
            m.default_swing_ratio.is_finite() && (0.5..=0.75).contains(&m.default_swing_ratio),
            "meter.default_swing_ratio",
            "attendu 0.5..0.75",
        )?;
        check(
            m.min_bpm.is_finite()
                && m.max_bpm.is_finite()
                && (40.0..=300.0).contains(&m.min_bpm)
                && m.min_bpm <= m.max_bpm
                && m.max_bpm <= 300.0,
            "meter.min_bpm",
            "plage finie ordonnée dans 40..300",
        )?;
        check(
            m.default_bpm.is_finite() && (m.min_bpm..=m.max_bpm).contains(&m.default_bpm),
            "meter.default_bpm",
            "tempo hors plage",
        )?;
        check(
            !self.form.parts.is_empty() && self.form.parts.len() <= 32,
            "form.parts",
            "1..32 parties requises",
        )?;
        for (name, value) in [
            ("repeat_variation", self.form.repeat_variation),
            ("tour_variation", self.form.tour_variation),
        ] {
            check(
                value.is_finite() && (0.0..=1.0).contains(&value),
                &format!("form.{name}"),
                "probabilité finie attendue dans 0..1",
            )?;
        }
        check(
            !self.form.variation_operations.is_empty()
                && self.form.variation_operations.iter().collect::<HashSet<_>>().len()
                    == self.form.variation_operations.len(),
            "form.variation_operations",
            "opérations non vides et uniques requises",
        )?;
        check(self.form.opening_retries <= 10000, "form.opening_retries", "attendu 0..10000")?;
        for (name, value) in [
            ("contour_window_semitones", self.form.contour_window_semitones),
            ("register_tolerance_semitones", self.form.register_tolerance_semitones),
        ] {
            check(
                value.is_finite() && (0.0..=127.0).contains(&value),
                &format!("form.{name}"),
                "attendu 0..127 fini",
            )?;
        }
        check(
            (0..=28).contains(&self.form.max_leap_degrees),
            "form.max_leap_degrees",
            "attendu 0..28",
        )?;
        check(
            self.form.varied_end_keep.is_finite()
                && self.form.varied_end_keep > 0.0
                && self.form.varied_end_keep < 1.0,
            "form.varied_end_keep",
            "fraction finie strictement entre 0 et 1 requise",
        )?;
        check(
            self.form.cadence_min_units > 0
                && self.form.cadence_min_units <= self.melody.cell_units,
            "form.cadence_min_units",
            "durée positive au plus égale à melody.cell_units requise",
        )?;
        check(
            self.form.cadence_search_from.is_finite()
                && (0.0..=1.0).contains(&self.form.cadence_search_from),
            "form.cadence_search_from",
            "fraction finie attendue dans 0..1",
        )?;
        let mut names = HashSet::new();
        for (i, part) in self.form.parts.iter().enumerate() {
            let field = format!("form.parts[{i}]");
            check(
                !part.name.is_empty() && names.insert(&part.name),
                &format!("{field}.name"),
                "nom non vide et unique requis",
            )?;
            check(
                !part.roles.is_empty() && part.roles.len() <= 255,
                &format!("{field}.roles"),
                "1..255 mesures requises",
            )?;
            check(
                (-24..=24).contains(&part.melody_center_offset),
                &format!("{field}.melody_center_offset"),
                "attendu -24..24",
            )?;
            let mut muted = HashSet::new();
            check(
                part.tracks_off.iter().all(|t| muted.insert(*t)),
                &format!("{field}.tracks_off"),
                "piste unique requise (doublon)",
            )?;
            check(
                part.phrase_ends.iter().all(|&bar| bar > 0 && bar <= part.roles.len())
                    && part.phrase_ends.windows(2).all(|w| w[0] < w[1]),
                &format!("{field}.phrase_ends"),
                "frontières 1-based strictement croissantes dans la partie",
            )?;
            if let Some(bars) = &part.ornament_protected_bars {
                check(
                    bars.iter().all(|&bar| bar > 0 && bar <= part.roles.len())
                        && bars.windows(2).all(|w| w[0] < w[1]),
                    &format!("{field}.ornament_protected_bars"),
                    "mesures protégées 1-based strictement croissantes dans la partie",
                )?;
            }
            let mut rhythm_bars = HashSet::new();
            for (r, rhythm) in part.rhythm.iter().enumerate() {
                let rhythm_field = format!("{field}.rhythm[{r}]");
                check(
                    rhythm.bar > 0
                        && rhythm.bar <= part.roles.len()
                        && rhythm_bars.insert(rhythm.bar),
                    &rhythm_field,
                    "position 1-based existante et unique requise",
                )?;
                check(
                    !rhythm.patterns.is_empty() && rhythm.patterns.len() <= 256,
                    &rhythm_field,
                    "1..256 motifs rythmiques requis",
                )?;
                check_weights(rhythm.patterns.iter().map(|p| p.weight), &rhythm_field)?;
                for pattern in &rhythm.patterns {
                    check(
                        !pattern.durations.is_empty()
                            && pattern.durations.iter().all(|&d| d > 0)
                            && pattern
                                .durations
                                .iter()
                                .try_fold(0usize, |sum, &d| sum.checked_add(d))
                                == Some(self.melody.cell_units),
                        &rhythm_field,
                        "durées positives en unités de cellule couvrant exactement la mesure",
                    )?;
                }
            }
            for (bar, role) in part.roles.iter().enumerate() {
                role.validate(&self.form, i, bar, &format!("{field}.roles[{bar}]"))?;
            }
            if let Some(ending) = &part.second_ending {
                check(
                    self.form.sequence.iter().filter(|&&part| part == i).count() >= 2,
                    &format!("{field}.second_ending"),
                    "une seconde fin exige au moins deux passes",
                )?;
                ending.validate(
                    &self.form,
                    i,
                    part.roles.len() - 1,
                    &format!("{field}.second_ending"),
                )?;
            }
        }
        check(
            !self.form.sequence.is_empty() && self.form.sequence.len() <= 256,
            "form.sequence",
            "1..256 passes requises",
        )?;
        for (i, &part) in self.form.sequence.iter().enumerate() {
            check(part < self.form.parts.len(), &format!("form.sequence[{i}]"), "partie inconnue")?;
        }
        check(
            (0..self.form.parts.len()).all(|p| self.form.sequence.contains(&p)),
            "form.sequence",
            "chaque partie doit être jouée",
        )?;
        check(
            self.melody.cell_units.checked_mul(m.steps_per_unit) == Some(m.steps_per_bar),
            "melody.cell_units",
            "cell_units × steps_per_unit doit couvrir une mesure",
        )?;
        self.melody.cells.validate().map_err(|e| ProfileError::new("melody.cells", e))?;
        if let Some(difficulty) = &self.melody.difficulty {
            difficulty.validate(self.melody.cell_units)?;
        }
        for (i, cell) in self.melody.cells.cells.iter().enumerate() {
            check(
                cell.notes.len() == self.melody.cell_units,
                &format!("melody.cells.cells[{i}].notes"),
                "longueur différente de cell_units",
            )?;
        }
        // Rôles que la forme emploie, seconde fin comprise.
        let roles =
            || self.form.parts.iter().flat_map(|p| p.roles.iter().chain(p.second_ending.iter()));
        if roles().any(ProfileRole::uses_varied_end) {
            check(
                self.melody.cell_units >= 2,
                "melody.cell_units",
                "VariedEndOf exige au moins deux unités",
            )?;
            let split = self.form.varied_end_split(self.melody.cell_units);
            let endings =
                self.melody.cells.cells.iter().filter(|cell| {
                    matches!(cell.notes[split], crate::compose::CellNote::Degree(_))
                });
            check(
                split > 0
                    && endings.clone().any(|a| {
                        endings.clone().any(|b| {
                            !crate::compose::melody::same_degree_classes(
                                &a.notes[split..],
                                &b.notes[split..],
                            )
                        })
                    }),
                "melody.cells",
                "VariedEndOf exige deux fins distinctes avec attaque à mi-mesure",
            )?;
        }
        // Banques exigées par les seuls rôles employés ; un rôle libre ne compte que
        // pour un poids positif.
        let free = self.melody.params.free_role_weights();
        for role in crate::compose::CellRole::ALL {
            check(
                !roles().any(|r| r.needs_cell_role(role, &free))
                    || self
                        .melody
                        .cells
                        .cells
                        .iter()
                        .any(|c| c.role == role && c.respects_cadence()),
                &format!("melody.cells.{role:?}"),
                "aucune cellule éligible pour ce rôle",
            )?;
        }
        check(
            !self.melody.key_modes.is_empty() && self.melody.key_modes.iter().any(|k| k.weight > 0),
            "melody.key_modes",
            "distribution non vide et poids total positif requis",
        )?;
        check(
            self.melody.key_modes.iter().map(|k| u64::from(k.weight)).sum::<u64>()
                <= u64::from(u32::MAX),
            "melody.key_modes",
            "somme des poids trop grande",
        )?;
        for (i, key) in self.melody.key_modes.iter().enumerate() {
            check(key.key < 12, &format!("melody.key_modes[{i}].key"), "attendu 0..11")?;
        }
        for (name, units) in
            [("strong_units", &self.melody.strong_units), ("weak_units", &self.melody.weak_units)]
        {
            check(
                units.iter().all(|&u| u < self.melody.cell_units),
                &format!("melody.{name}"),
                "indice hors cellule",
            )?;
        }
        let p = &self.melody.params;
        check(
            p.tessitura_min <= p.tessitura_max
                && p.tessitura_max <= 127
                && p.tessitura_max - p.tessitura_min >= 12,
            "melody.params.tessitura_min",
            "tessiture MIDI d'au moins une octave requise",
        )?;
        check(
            (p.tessitura_min..=p.tessitura_max).contains(&p.melody_center_midi),
            "melody.params.melody_center_midi",
            "centre hors tessiture",
        )?;
        check(
            p.tonic_midi_min <= p.tonic_midi_max && p.tonic_midi_max <= 127,
            "melody.params.tonic_midi_min",
            "plage MIDI ordonnée requise",
        )?;
        check(
            p.continuity_max_retries > 0 && p.continuity_max_retries <= 10000,
            "melody.params.continuity_max_retries",
            "attendu 1..10000",
        )?;
        check(
            p.max_continuity_step_distance >= 0,
            "melody.params.max_continuity_step_distance",
            "distance positive requise",
        )?;
        check(
            (1..=127).contains(&p.base_velocity),
            "melody.params.base_velocity",
            "attendu 1..127",
        )?;
        check(
            free.iter()
                .try_fold(0u32, |sum, &(_, w)| sum.checked_add(w))
                .is_some_and(|total| total > 0 || !roles().any(ProfileRole::draws_free_cell)),
            "melody.params.weight_role_run",
            "poids libres : somme sans débordement, positive si la forme emploie un rôle libre",
        )?;
        check(
            matches!(
                self.harmony.model.as_str(),
                "melody_functional" | "rewrite_functional" | "loop" | "none"
            ),
            "harmony.model",
            "modèles disponibles : melody_functional, rewrite_functional, loop, none",
        )?;
        check(
            self.harmony.steps_per_chord > 0
                && m.steps_per_bar.is_multiple_of(self.harmony.steps_per_chord),
            "harmony.steps_per_chord",
            "doit diviser steps_per_bar",
        )?;
        crate::models::chord_loop::validate(self)?;
        if self.harmony.model == "rewrite_functional" {
            check(self.harmony.max_recursion <= 16, "harmony.max_recursion", "attendu 0..16")?;
            check(
                !self.harmony.rules.is_empty() && self.harmony.rules.len() <= 256,
                "harmony.rules",
                "1..256 règles requises pour rewrite_functional",
            )?;
            let mut total = 0.0f32;
            for (i, rule) in self.harmony.rules.iter().enumerate() {
                check(
                    rule.weight.is_finite()
                        && rule.weight >= 0.0
                        && !rule.rhs.is_empty()
                        && rule.rhs.len() <= 64
                        && rule.min_valence.is_finite()
                        && rule.max_valence.is_finite()
                        && (-1.0..=1.0).contains(&rule.min_valence)
                        && (rule.min_valence..=1.0).contains(&rule.max_valence),
                    &format!("harmony.rules[{i}]"),
                    "poids fini positif ou nul, 1..64 symboles, valences ordonnées dans -1..1",
                )?;
                total += rule.weight
                    * crate::models::rewrite::GrammarStyle::Extended.category_weight(rule.category);
            }
            check(
                total.is_finite() && total > 0.0,
                "harmony.rules",
                "somme des poids effectifs finie positive",
            )?;
        }
        let mut modes = HashSet::new();
        for (i, entry) in self.harmony.candidates.iter().enumerate() {
            check(
                modes.insert(entry.mode) && !entry.chords.is_empty(),
                &format!("harmony.candidates[{i}]"),
                "mode unique et accords non vides requis",
            )?;
            check(
                entry.chords.iter().any(|c| c.degree == crate::compose::ChordDegree::I)
                    && entry.chords.iter().any(|c| c.degree == crate::compose::ChordDegree::V),
                &format!("harmony.candidates[{i}].chords"),
                "tonique I et dominante V requises",
            )?;
        }
        let reachable = self.reachable_modes();
        check(
            self.harmony.model != "melody_functional"
                || reachable.iter().all(|mode| modes.contains(mode)),
            "harmony.candidates",
            "accords requis pour chaque mode atteignable (fixed_tonality ou key_modes, color, parallel_modes)",
        )?;
        for mode in reachable.iter().filter(|_| self.fixed_tonality.is_none()) {
            if mode.is_minor() {
                check(
                    self.dynamics.parallel_modes.iter().any(|c| c.dark == *mode),
                    "dynamics.parallel_modes",
                    "chaque mode sombre atteignable requiert sa bascule depuis un mode clair",
                )?;
            } else {
                check(
                    self.dynamics.parallel_modes.iter().any(|c| c.bright == *mode),
                    "dynamics.parallel_modes",
                    "chaque mode clair atteignable requiert sa bascule vers un mode sombre",
                )?;
            }
        }
        if let Some(a) = &self.accompaniment {
            check(
                self.harmony.model != "none" || a.bass.motifs.is_empty(),
                "accompaniment.bass.motifs",
                "les motifs de basse demandent une harmonie qui joue des accords",
            )?;
            check(
                self.harmony.model != "none" || a.bass.templates.is_empty(),
                "accompaniment.bass.templates",
                "les gabarits de basse demandent une harmonie qui joue des accords",
            )?;
            check(
                self.harmony.model != "none" || a.bass.walking.is_none(),
                "accompaniment.bass.walking",
                "la marche de basse demande une harmonie qui joue des accords",
            )?;
            a.validate_accompaniment(
                m.steps_per_bar,
                m.steps_per_pulse,
                self.harmony.steps_per_chord,
                &self.form.parts,
            )?;
        } else {
            check(
                self.harmony.model == "none",
                "accompaniment",
                "section accompaniment requise sauf pour le modèle d'harmonie none",
            )?;
        }
        self.percussion.validate().map_err(|e| ProfileError::new("percussion", e))?;
        for (i, pattern) in self
            .percussion
            .patterns
            .iter()
            .chain(self.percussion.cadence_patterns.iter())
            .enumerate()
        {
            check(
                pattern.euclidean_steps().is_none_or(|steps| steps == m.steps_per_bar),
                &format!("percussion.patterns[{i}].euclid.steps"),
                "doit égaler meter.steps_per_bar",
            )?;
            check(
                pattern.hits.iter().all(|h| h.step < m.steps_per_bar),
                &format!("percussion.patterns[{i}].hits"),
                "pas hors mesure",
            )?;
            check(
                pattern
                    .part
                    .as_ref()
                    .is_none_or(|name| self.form.parts.iter().any(|p| &p.name == name)),
                &format!("percussion.patterns[{i}].part"),
                "partie inconnue dans form.parts",
            )?;
        }
        let part_names: Vec<&str> = self.form.parts.iter().map(|p| p.name.as_str()).collect();
        self.percussion.validate_phrasing(m.steps_per_bar, &part_names)?;
        check(
            self.percussion.low_note <= 127 && self.percussion.high_note <= 127,
            "percussion.low_note",
            "notes MIDI dans 0..127",
        )?;
        let i = &self.instruments;
        check(i.melody_program <= 127, "instruments.melody_program", "programme MIDI dans 0..127")?;
        if let Some(program) = i.countermelody_program {
            check(
                program <= 127,
                "instruments.countermelody_program",
                "programme MIDI dans 0..127",
            )?;
        }
        if let Some(chords) = i.chords_program {
            check(chords <= 127, "instruments.chords_program", "programme MIDI dans 0..127")?;
        }
        if let Some(bass) = i.bass_program {
            check(bass <= 127, "instruments.bass_program", "programme MIDI dans 0..127")?;
        }
        check(
            i.percussion_program <= 127,
            "instruments.percussion_program",
            "programme MIDI dans 0..127",
        )?;
        check(i.percussion_bank <= 255, "instruments.percussion_bank", "banque SF2 dans 0..255")?;
        for (track, spec) in &self.odin {
            self.validate_odin_spec(*track, spec, &format!("odin.{}", track.name()))?;
        }
        self.arrangement.validate().map_err(|error| {
            use crate::compose::ArrangementError as E;
            let field = match &error {
                E::ToursPerTuneOutOfRange(_) => "arrangement.tours_per_tune".into(),
                E::TourOutOfRange { track, .. } => format!("arrangement.entries.{track:?}.tour"),
                E::PassOutOfRange { track, .. } => format!("arrangement.entries.{track:?}.pass"),
                E::AlternationWithoutEntry(track) => format!("arrangement.alternation.{track:?}"),
                E::AlternationPeriodOutOfRange { track, .. } => {
                    format!("arrangement.alternation.{track:?}.period")
                }
                E::AlternationPlayOutOfRange { track, .. } => {
                    format!("arrangement.alternation.{track:?}.play")
                }
                E::AlternationPhaseOutOfRange { track, .. } => {
                    format!("arrangement.alternation.{track:?}.phase")
                }
                E::PickupEighthsOutOfRange(_) => "arrangement.intro.pickup_eighths".into(),
                E::IntroBarsOutOfRange { role, .. } | E::IntroWeightZero { role } => {
                    let index = self
                        .arrangement
                        .intro
                        .forms
                        .iter()
                        .position(|f| f.role == *role)
                        .unwrap_or(0);
                    let field =
                        if matches!(error, E::IntroWeightZero { .. }) { "weight" } else { "bars" };
                    format!("arrangement.intro.forms[{index}].{field}")
                }
                _ => "arrangement".into(),
            };
            ProfileError::new(field, error)
        })?;
        for track in crate::timeline::TrackId::ALL {
            if let Some(entry) = self.arrangement.entry_opt(track) {
                let path = format!("arrangement.entries.{track:?}");
                check(
                    entry.part.0 < self.form.parts.len(),
                    &format!("{path}.part"),
                    "partie inconnue",
                )?;
                check(
                    entry.pass > 0
                        && self.form.sequence.iter().filter(|&&part| part == entry.part.0).count()
                            >= entry.pass,
                    &format!("{path}.pass"),
                    "passe absente du schéma joué",
                )?;
            } else {
                check(
                    !self.has_track(track),
                    &format!("arrangement.entries.{track:?}"),
                    "piste obligatoire manquante dans l'arrangement",
                )?;
            }
        }
        check(
            usize::from(self.arrangement.intro.pickup_eighths) <= self.melody.cell_units,
            "arrangement.intro.pickup_eighths",
            "la levée dépasse la mesure",
        )?;
        self.dynamics.validate().map_err(|error| {
            let field = error.split(':').next().unwrap_or("dynamics");
            ProfileError::new(format!("dynamics.{field}"), &error)
        })?;
        if let Some(arc) = &self.arc {
            arc.validate(self, "arc")?;
        }
        self.session.validate(self)?;
        if let Some(swing) = &self.swing {
            swing.validate()?;
        }
        if self.clave.is_none() {
            let chords = self.accompaniment.iter().flat_map(|a| a.chords.phrases.iter());
            for (i, phrase) in chords.enumerate() {
                check(
                    phrase.clave.is_none(),
                    &format!("accompaniment.chords.phrases[{i}].clave"),
                    "section [clave] requise",
                )?;
            }
            for (i, phrase) in self.percussion.phrases.iter().enumerate() {
                check(
                    phrase.clave.is_none(),
                    &format!("percussion.phrases[{i}].clave"),
                    "section [clave] requise",
                )?;
            }
        }
        Ok(())
    }
}

impl StyleProfile {
    /// Valide la spécification Odin de `track` ; `path` : chemin de la spécification dans le
    /// profil (`odin.Bass`, ou `session.variants[2].odin.Bass`).
    pub(crate) fn validate_odin_spec(
        &self,
        track: TrackId,
        spec: &crate::odin::OdinTrackSpec,
        path: &str,
    ) -> Result<(), ProfileError> {
        check(
            self.instruments.program(track).is_some(),
            path,
            "programme SoundFont requis (rendu sans `odin`)",
        )?;
        check(
            (1..=crate::odin::ODIN_MAX_ZONES).contains(&spec.zones.len()),
            &format!("{path}.zones"),
            "1 à 4 zones requises, dont le défaut final",
        )?;
        for (index, zone) in spec.zones.iter().enumerate() {
            let field = format!("{path}.zones[{index}]");
            check(
                zone.when.is_none() == (index + 1 == spec.zones.len()),
                &format!("{field}.when"),
                "seule la dernière zone doit être sans when (défaut obligatoire)",
            )?;
            if let Some(when) = zone.when {
                let axes = [
                    ("arousal", when.arousal, 0.0),
                    ("valence", when.valence, -1.0),
                    ("density", when.density, 0.0),
                    ("tension", when.tension, 0.0),
                ];
                check(
                    axes.iter().any(|(_, bounds, _)| bounds.is_some()),
                    &format!("{field}.when"),
                    "when doit borner au moins un axe émotionnel",
                )?;
                for (axis, bounds, floor) in axes {
                    if let Some([min, max]) = bounds {
                        check(
                            min.is_finite()
                                && max.is_finite()
                                && floor <= min
                                && min <= max
                                && max <= 1.0,
                            &format!("{field}.when.{axis}"),
                            &format!("bornes finies inclusives ordonnées dans {floor}..1"),
                        )?;
                    }
                }
            }
            check(
                !zone.preset.is_empty() && zone.preset.len() <= crate::odin::ODIN_PRESET_NAME_CAP,
                &format!("{field}.preset"),
                "nom de preset non vide de 64 octets au plus",
            )?;
            check(
                !zone.preset.contains('/') && !zone.preset.contains('\\'),
                &format!("{field}.preset"),
                "nom de preset sans chemin (`<nom>.odin` fourni par l'hôte)",
            )?;
            check(
                zone.level_db.is_finite() && (-60.0..=12.0).contains(&zone.level_db),
                &format!("{field}.level_db"),
                "niveau de zone fini dans -60..12 dB",
            )?;
            check(
                zone.glide_ms.is_finite()
                    && (zone.glide_ms == 0.0 || (40.0..=500.0).contains(&zone.glide_ms)),
                &format!("{field}.glide_ms"),
                "temps nominal de glissando fini : 0 (désactivé) ou 40..500 ms",
            )?;
            check(
                (-24..=24).contains(&zone.transpose),
                &format!("{field}.transpose"),
                "transposition du preset dans -24..24 demi-tons",
            )?;
            check(
                zone.morph.len() <= crate::odin::ODIN_MAX_RULES,
                &format!("{field}.morph"),
                &format!("au plus {} règles par zone", crate::odin::ODIN_MAX_RULES),
            )?;
            let mut seen = [false; crate::odin::OdinMorphParam::COUNT];
            for rule in &zone.morph {
                let slot = rule.param.index();
                check(!seen[slot], &format!("{field}.morph"), "paramètre unique par zone")?;
                seen[slot] = true;
                check(
                    [rule.arousal, rule.valence, rule.density, rule.tension]
                        .iter()
                        .all(|gain| gain.is_finite()),
                    &format!("{field}.morph"),
                    "gains de morphing finis",
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_and_external_profiles_match() -> Result<(), Box<dyn std::error::Error>> {
        let embedded = StyleProfile::default();
        let external =
            StyleProfile::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../profiles/reel_quebecois"))?;
        assert_eq!(embedded, external);
        assert_eq!(StyleProfile::from_toml(&embedded.to_toml()?)?, embedded);
        Ok(())
    }
    #[test]
    fn invalid_boundaries_name_the_field() {
        let mut p = StyleProfile::default();
        p.meter.steps_per_pulse = 0;
        assert_eq!(p.validate().unwrap_err().field, "meter.steps_per_pulse");
        p = StyleProfile::default();
        p.form.parts[0].roles[0] = ImposedRole::CopyOf(1).into();
        assert_eq!(p.validate().unwrap_err().field, "form.parts[0].roles[0]");
        p = StyleProfile::default();
        p.form.sequence.push(99);
        assert_eq!(p.validate().unwrap_err().field, "form.sequence[4]");
        p = StyleProfile::default();
        p.harmony.steps_per_chord = 0;
        assert_eq!(p.validate().unwrap_err().field, "harmony.steps_per_chord");
    }
}
