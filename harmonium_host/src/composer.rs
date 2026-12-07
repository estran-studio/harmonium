//! MusicComposer - Main-thread music generation, decoupled from audio playback.
//!
//! Owns the generation side: writehead, generator, musical params,
//! emotion mapping, and measure snapshots. Callable directly (no audio stream needed).

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use arrayvec::ArrayString;
use harmonium_core::{
    compose::{BarRole, TuneGenerator, TunePlan},
    host_resources::{HostResources, MissingResource},
    log,
    odin::OdinPatches,
    params::{MusicalParams, SessionConfig, TimeSignature},
    session::session_rng,
    timeline::Writehead,
    tuning::TuningParams,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::{
    mapper::GameControls,
    playback::{TaggedMeasure, is_unloaded, unpack},
};

/// Slots of the staged ring kept for the bars next to the playhead (see
/// `MusicComposer::stage_bar`).
const URGENT_SLOTS: usize = 8;

/// Main-thread music composer. Generates measures synchronously.
///
/// This struct owns the generation pipeline: Generator, Writehead,
/// MusicalParams, GameControls, and the measure ring buffer producer.
/// It reads the packed transport position via an `Arc<AtomicU64>` shared
/// with PlaybackEngine.
pub struct MusicComposer {
    pub config: SessionConfig,

    // Generation
    generator: TuneGenerator,
    writehead: Writehead,
    // Handoff: staged measures (composer → playback) and returned boxes
    // (playback → composer). The timeline is the source of truth; `published`
    // mirrors what playback is believed to hold (bar → epoch at stage time).
    measure_tx: rtrb::Producer<TaggedMeasure>,
    return_rx: rtrb::Consumer<TaggedMeasure>,
    published: BTreeMap<usize, u64>,
    // Generation epoch, bumped by every invalidation/seek/reset. Staged
    // boxes carry it; playback treats older boxes as stale.
    epoch: u64,
    // Smallest bar the playback engine must evict (>= bar), set by the last
    // invalidation/seek/reset. Drained by whoever owns the command ring
    // (the live host) via `take_pending_drop`, as `DropFrom`.
    pending_drop: Option<usize>,
    // Pending GM Program Change commands `(channel, program)` queued on style change.
    pending_program_changes: Vec<(u8, u8)>,
    // Seek commanded by the composer that the playback engine has not
    // published yet (see `playhead`).
    pending_seek: Option<usize>,

    // State
    musical_params: MusicalParams,
    rng: ChaCha8Rng,
    sample_rate: f64,

    // Seed + init params (for deterministic seek replay)
    session_seed: u64,

    // Game controls: emotions, emotion mode, direct-tempo override (shared
    // semantics with the time plan's dated commands).
    controls: GameControls,

    // Report cache (chord info from last generated measure)
    last_chord_name: ArrayString<64>,
    last_chord_root_offset: i32,
    last_chord_is_minor: bool,

    // Pending measure snapshots for the frontend
    pending_measure_snapshots: Vec<harmonium_core::report::MeasureSnapshot>,
    /// Mesures entendues, collectées exclusivement sur le thread principal.
    score_recording: Option<(Vec<harmonium_core::timeline::Measure>, Option<usize>)>,

    // Shared transport position, packed (bar, step) — written by
    // PlaybackEngine, read here as the bar
    transport_position: Arc<AtomicU64>,

    // Ressources de l'hôte audio (banques, presets Odin) : `None` hors hôte.
    host_resources: Option<HostResources>,
    #[cfg(feature = "odin")]
    odin_dispatch: Option<harmonium_audio::odin_bank::OdinDispatch>,
    odin_selected: [Option<usize>; harmonium_core::timeline::TrackId::ALL.len()],
    #[cfg(feature = "odin")]
    odin_last_morph: Option<[OdinPatches; 2]>,
    // Ressources désignées par le profil actif et absentes de l'hôte.
    missing: Vec<MissingResource>,
    // Identifiant du profil dont `missing` a été calculé.
    checked_profile: String,
}

impl MusicComposer {
    /// Create a new MusicComposer.
    pub fn new(
        sample_rate: f64,
        measure_tx: rtrb::Producer<TaggedMeasure>,
        return_rx: rtrb::Consumer<TaggedMeasure>,
        transport_position: Arc<AtomicU64>,
    ) -> Self {
        use rand::Rng;
        let session_seed: u64 = rand::thread_rng().r#gen();
        Self::new_with_seed(sample_rate, measure_tx, return_rx, transport_position, session_seed)
    }

    /// Create with explicit seed for deterministic output.
    pub fn new_with_seed(
        sample_rate: f64,
        measure_tx: rtrb::Producer<TaggedMeasure>,
        return_rx: rtrb::Consumer<TaggedMeasure>,
        transport_position: Arc<AtomicU64>,
        session_seed: u64,
    ) -> Self {
        let rng = session_rng(session_seed);

        let tuning = TuningParams::default();

        let mut musical_params = MusicalParams::default();
        let meter = &tuning.profile.meter;
        musical_params.apply_profile_meter(&tuning.profile);
        musical_params.profile_mix = tuning.profile.mix.prepare(sample_rate);
        let bpm = musical_params.bpm;
        let config = SessionConfig {
            bpm,
            steps: meter.steps_per_bar,
            pulses: usize::from(meter.pulse_spec().pulses_per_bar),
        };
        log::info(&format!(
            "MusicComposer - Session: profil {} | BPM: {:.1}",
            musical_params.profile_id, bpm
        ));
        let generator = TuneGenerator::new(musical_params.clone(), tuning);

        let writehead = Writehead::new(sample_rate, 4);

        Self {
            config,
            generator,
            writehead,
            measure_tx,
            return_rx,
            published: BTreeMap::new(),
            epoch: 0,
            pending_drop: None,
            pending_seek: None,
            pending_program_changes: Vec::new(),
            musical_params,
            rng,
            sample_rate,
            session_seed,
            controls: GameControls::new(bpm),
            last_chord_name: ArrayString::new(),
            last_chord_root_offset: 0,
            last_chord_is_minor: false,
            pending_measure_snapshots: Vec::new(),
            score_recording: None,
            transport_position,
            host_resources: None,
            #[cfg(feature = "odin")]
            odin_dispatch: None,
            odin_selected: [None; harmonium_core::timeline::TrackId::ALL.len()],
            #[cfg(feature = "odin")]
            odin_last_morph: None,
            missing: Vec::new(),
            checked_profile: String::new(),
        }
    }

    /// Generate a specific number of bars synchronously.
    /// No audio stream needed — called directly on the main thread.
    pub fn generate_bars(&mut self, count: usize) {
        let old_lookahead = self.writehead.lookahead;
        self.writehead.lookahead = count;
        self.generate_ahead();
        self.writehead.lookahead = old_lookahead;
    }

    /// Generate measures ahead of the playhead, staging them for playback.
    ///
    /// Also drains the return ring (deallocating played boxes here, on the
    /// main thread) and republishes generated-but-unstaged bars — e.g. after
    /// a `DropFrom` eviction or ring backpressure. Staging stops at the first
    /// full ring and resumes on the next call; generation itself always runs
    /// to the lookahead bound, itself capped at the timeline capacity (see
    /// `Writehead::needs_generation`).
    pub fn generate_ahead(&mut self) {
        self.generate(usize::MAX);
    }

    /// Compose and stage, right away, the bar the playhead waits on when the
    /// playback engine holds no measure for it (after a seek, at startup):
    /// the first callback that follows finds it instead of underflowing.
    /// Bars behind it are left to `generate_ahead`.
    pub fn stage_playhead_bar(&mut self) {
        if self.playhead().1 {
            self.generate(1);
        }
    }

    /// `generate_ahead`, handling at most `max_bars` bars (generated or
    /// restaged from the timeline).
    fn generate(&mut self, max_bars: usize) {
        self.drain_returned();
        self.republish_missing();

        let playhead_bar = self.playhead().0;

        let mut staging_open = true;
        let mut budget = max_bars;
        while budget > 0 && self.writehead.needs_generation(playhead_bar) {
            budget -= 1;
            let bar_idx = self.writehead.current_bar;

            // If this bar already exists in the timeline (e.g. after seek),
            // ensure it is staged and advance.
            if self.writehead.timeline.get_measure(bar_idx).is_some() {
                if staging_open && !self.is_published(bar_idx) {
                    staging_open = self.stage_bar(bar_idx);
                }
                if let Some(existing) = self.writehead.timeline.get_measure(bar_idx) {
                    let mut snapshot =
                        harmonium_core::report::MeasureSnapshot::from_measure(existing);
                    snapshot.composition_bpm = self.composition_bpm();
                    self.pending_measure_snapshots.push(snapshot);
                }
                self.writehead.current_bar = bar_idx + 1;
                continue;
            }

            let measure = self.generator.generate_measure(bar_idx, &mut self.rng);

            // Update report cache
            self.last_chord_name =
                ArrayString::from(&measure.chord_context.chord_name).unwrap_or_default();
            self.last_chord_root_offset = measure.chord_context.root_offset;
            self.last_chord_is_minor = measure.chord_context.is_minor;

            let mut snapshot = harmonium_core::report::MeasureSnapshot::from_measure(&measure);
            snapshot.composition_bpm = self.composition_bpm();
            self.pending_measure_snapshots.push(snapshot);

            self.writehead.commit_measure(measure);
            if staging_open && !self.is_published(bar_idx) {
                staging_open = self.stage_bar(bar_idx);
            }
        }
        self.capture_recording_bar();
    }

    /// Whether `bar` was staged in the current epoch (and not returned or
    /// evicted since).
    fn is_published(&self, bar: usize) -> bool {
        self.published.get(&bar).is_some_and(|epoch| *epoch == self.epoch)
    }

    /// Playhead as the composer must reason about it: `(bar, unloaded)`.
    /// `unloaded` is set while the playback engine holds no measure for that
    /// bar (startup, after a seek, after an underflow): nothing of it has
    /// sounded, so it may still be replaced. A seek the composer commanded
    /// counts as done from the command on, until the engine publishes a
    /// position at the target — the transport atomic only moves when the
    /// audio callback runs, and stays behind while the stream is paused.
    fn playhead(&mut self) -> (usize, bool) {
        let packed = self.transport_position.load(Ordering::Relaxed);
        if let Some(target) = self.pending_seek {
            if unpack(packed).0 != target {
                return (target, true);
            }
            self.pending_seek = None;
        }
        (unpack(packed).0, is_unloaded(packed))
    }

    /// Stage timeline bar `bar` for playback (epoch-tagged box). Returns
    /// false on ring backpressure — the caller stops staging and retries on
    /// the next `generate_ahead`. Only the ring push can fail; a bar missing
    /// from the timeline is skipped (it is generated by the main loop).
    /// The last [`URGENT_SLOTS`] ring slots are kept for the bars the
    /// playhead reaches first: boxes of a replaced epoch may still fill the
    /// ring while the audio callback has not run, and the bar about to play
    /// must still find room.
    fn stage_bar(&mut self, bar: usize) -> bool {
        let reserve = if bar < self.playhead().0 + URGENT_SLOTS { 0 } else { URGENT_SLOTS };
        if self.measure_tx.slots() <= reserve {
            return false;
        }
        let Some(measure) = self.writehead.timeline.get_measure(bar) else { return true };
        let mut prepared = measure.clone();
        prepared.prepare_playback();
        let staged = TaggedMeasure { epoch: self.epoch, measure: Box::new(prepared) };
        match self.measure_tx.push(staged) {
            Ok(()) => {
                self.published.insert(bar, self.epoch);
                true
            }
            Err(_) => false,
        }
    }

    /// Republish generated bars the playback engine no longer holds: staging
    /// lost to a `DropFrom` eviction or to ring backpressure. Only bars in
    /// `[playhead, writehead)` present in the timeline are republished, in
    /// order, stopping at the first full ring.
    fn republish_missing(&mut self) {
        let playhead_bar = self.playhead().0;
        let end = self.writehead.current_bar;
        for bar in playhead_bar..end {
            if self.is_published(bar) {
                continue;
            }
            if self.writehead.timeline.get_measure(bar).is_none() {
                continue;
            }
            if !self.stage_bar(bar) {
                break;
            }
        }
    }

    /// Libère les Box sur le thread principal ; seules les mesures futures
    /// rendues sont à republier. L'acquittement de la mesure en cours reste
    /// jusqu'à l'avancée du transport, même si son dernier pas a déjà rendu sa Box.
    fn drain_returned(&mut self) {
        #[cfg(feature = "odin")]
        if let Some(dispatch) = &mut self.odin_dispatch {
            dispatch.reclaim();
        }
        let playing_bar = self.playhead().0;
        self.published.retain(|&bar, _| bar >= playing_bar);
        while let Ok(returned) = self.return_rx.pop() {
            let bar = returned.measure.index;
            // La Box peut être rendue dès l'entrée du dernier pas, avant que sa fin
            // publie la mesure suivante. Garder l'acquittement de cette mesure :
            // la republier remplirait la fenêtre audio de copies déjà jouées.
            let playing_bar = self.playhead().0;
            if bar > playing_bar
                && self.published.get(&bar).is_some_and(|epoch| *epoch == returned.epoch)
            {
                self.published.remove(&bar);
            }
            // `returned` drops here, on the main thread.
        }
    }

    /// Move to a new generation epoch: previously staged boxes are stale.
    /// Bars below `evicted_from` stay in the timeline (their content is
    /// unchanged, so they keep playing) but are unstaged in `published`:
    /// the next `generate_ahead` restages them with the new epoch — the
    /// playback engine hands the stale copies back on sight of the newer
    /// same-index box, or sweeps them at load time. The caller forwards
    /// `take_pending_drop` as `DropFrom`.
    fn bump_epoch(&mut self, evicted_from: usize) {
        self.drain_returned();
        self.epoch += 1;
        // Snapshots not yet taken describe boxes that are now stale.
        self.pending_measure_snapshots.retain(|snapshot| snapshot.index < evicted_from);
        self.published.retain(|bar, _| *bar < evicted_from);
        self.pending_drop =
            Some(self.pending_drop.map_or(evicted_from, |bar| bar.min(evicted_from)));
    }

    /// Take the pending eviction request as `(bar, epoch)` for the owner of
    /// the command ring to send as `PlaybackCommand::DropFrom { bar }`.
    /// Returns `None` when playback holds nothing stale.
    pub fn take_pending_drop(&mut self) -> Option<(usize, u64)> {
        self.pending_drop.take().map(|bar| (bar, self.epoch))
    }

    /// Drain pending GM Program Change pairs `(logical_channel, program)` queued by
    /// a style transition (D10), to be forwarded as `PlaybackCommand::ProgramChange`.
    pub fn take_pending_program_changes(&mut self) -> Vec<(u8, u8)> {
        std::mem::take(&mut self.pending_program_changes)
    }

    /// Current generation epoch (tags every staged box).
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Drain pending measure snapshots (called by the live host).
    pub fn take_snapshots(&mut self) -> Vec<harmonium_core::report::MeasureSnapshot> {
        std::mem::take(&mut self.pending_measure_snapshots)
    }

    /// Invalidate future measures and regenerate from the next bar.
    /// Called when musical params change.
    ///
    /// The bar under the playhead is kept once the playback engine has
    /// loaded it: it is sounding, and a replacement would only be handed
    /// back. While the engine holds nothing for that bar (startup, after a
    /// seek or an underflow) nothing of it has sounded: if the composer had
    /// composed it, it is recomposed with the others, from the session seed
    /// as a seek to it would, so the first bar played carries the new
    /// parameters. A playhead parked past everything composed replays nothing.
    pub fn invalidate_future(&mut self) {
        let (playhead_bar, unloaded) = self.playhead();
        if unloaded && self.writehead.timeline.get_measure(playhead_bar).is_some() {
            self.writehead.timeline.invalidate_from(playhead_bar);
            self.generator.update_params(self.musical_params.clone());
            self.deterministic_seek(playhead_bar);
            return;
        }
        let regen_from = if self.writehead.timeline.get_measure(playhead_bar).is_some() {
            playhead_bar + 1
        } else {
            playhead_bar
        };

        self.writehead.timeline.invalidate_from(regen_from);
        self.generator.invalidate_future(playhead_bar);
        self.writehead.current_bar = regen_from;

        // New epoch: staged boxes at or past the cut are stale. The caller
        // forwards `take_pending_drop` as `DropFrom`; replacements are
        // staged by the next `generate_ahead`.
        self.bump_epoch(regen_from);

        // Sync generator with updated params and snap current_state
        // so new measures use the correct tempo/density immediately
        self.generator.update_params(self.musical_params.clone());
    }

    /// Invalidate measures beyond a preview window, preserving N bars ahead of playhead.
    ///
    /// Preview bars stay in the timeline and stay staged: the playback
    /// engine keeps reading them by index — no refill needed. Bars beyond
    /// are evicted (see `take_pending_drop`) and regenerated with new params.
    pub fn invalidate_after_preview(&mut self, preview_bars: usize) {
        let playhead_bar = self.playhead().0;
        let keep_until = playhead_bar + preview_bars;

        // Invalidate timeline from keep_until onward (preview bars stay intact)
        self.writehead.timeline.invalidate_from(keep_until);
        self.writehead.current_bar = keep_until;

        // New epoch: staged boxes at or past the cut are stale.
        self.bump_epoch(keep_until);

        // Update generator with new params
        self.generator.update_params(self.musical_params.clone());
    }

    /// Back to the active profile's defaults (emotions, direct tempo, swing,
    /// meter), same seed, replayed from bar 1. Staged boxes are stale (see
    /// `take_pending_drop`); the caller moves the playhead to bar 1.
    pub fn reset(&mut self) {
        let tuning = self.generator.tuning.clone();
        self.musical_params = MusicalParams::default();
        self.controls = GameControls::new(tuning.profile.meter.default_bpm);
        self.set_tuning(tuning);
        self.generator.forget_session_changes();
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
    }

    /// Clear timeline and writehead WITHOUT resetting musical_params.
    /// Use this when you want to regenerate from scratch with current settings.
    pub fn reset_timeline(&mut self) {
        self.writehead.reset();
        self.generator.reset_to_initial();
        self.generator.update_params(self.musical_params.clone());
        self.clear_staged();
    }

    /// Forget every staged box: new epoch, empty published set, full eviction
    /// pending (see `take_pending_drop`).
    fn clear_staged(&mut self) {
        self.drain_returned();
        self.epoch += 1;
        self.pending_measure_snapshots.clear();
        self.published.clear();
        self.pending_drop = Some(1);
    }

    /// Deterministic seek: reset RNG + generator, replay to target bar.
    ///
    /// After this call, the generator and RNG are in the exact state they would
    /// be at `target_bar` if generation had proceeded linearly from bar 1.
    /// Staged boxes from the target onward are evicted (see
    /// `take_pending_drop`) so they get regenerated.
    pub fn deterministic_seek(&mut self, target_bar: usize) {
        let target_bar = target_bar.max(1);

        // 1. Re-seed RNG from session seed (past initial key/scale draws)
        let mut rng = harmonium_core::session::session_rng(self.session_seed);
        // 3. Reset generator to initial state
        self.generator.reset_to_initial();

        // 4. Silent advance to target bar
        if target_bar > 1 {
            self.generator.silent_advance(target_bar, &mut rng);
        }

        // 5. Update state
        self.rng = rng;
        self.writehead.current_bar = target_bar;

        // 6. New epoch: staged boxes at or past the target are stale (the
        // caller forwards `take_pending_drop` as `DropFrom`). The timeline
        // is kept — replayed content is identical — so staged boxes below
        // the target stay valid.
        self.bump_epoch(target_bar);

        log::info(&format!("Deterministic seek to bar {target_bar}"));
    }

    /// [`Self::deterministic_seek`] for the owner of the command ring, which
    /// sends `PlaybackCommand::Seek(target)` next: until the playback engine
    /// publishes a position at the target, the composer reasons as if the
    /// playhead were already there (see [`Self::playhead`]).
    pub fn seek(&mut self, target_bar: usize) {
        self.deterministic_seek(target_bar);
        self.pending_seek = Some(target_bar.max(1));
    }

    /// [`Self::seek`] qui recompose depuis `target_bar` avec les paramètres courants : les
    /// mesures déjà composées à partir de cette mesure sont jetées au lieu d'être rejouées
    /// telles quelles. Pour un saut en arrière après un changement de tempo, qui ne touche que
    /// les mesures à venir (suivi d'une horloge externe : le tempo de l'horloge doit sonner).
    pub fn seek_recompose(&mut self, target_bar: usize) {
        let target_bar = target_bar.max(1);
        self.writehead.timeline.invalidate_from(target_bar);
        self.seek(target_bar);
    }

    /// Whether a seek commanded by the composer is not yet published by the
    /// playback engine.
    #[must_use]
    pub fn seek_in_flight(&self) -> bool {
        self.pending_seek.is_some()
    }

    /// Fixe la graine utilisée au prochain rejeu déterministe.
    fn apply_seed(&mut self, seed: u64) {
        self.session_seed = seed;
    }

    /// Generate a new melody with a fresh random seed.
    pub fn new_melody(&mut self) {
        use rand::Rng;
        let new_seed: u64 = rand::thread_rng().r#gen();
        log::info(&format!("New melody with seed {new_seed}"));
        self.apply_seed(new_seed);
        self.generator.forget_session_changes();
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
    }

    /// Set an explicit seed and regenerate from bar 1.
    pub fn set_seed(&mut self, seed: u64) {
        log::info(&format!("Set seed to {seed}"));
        self.apply_seed(seed);
        self.generator.forget_session_changes();
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
    }

    /// Impose la variante `index` de `[[session.variants]]` au groupe `group` (« les balais,
    /// quelle que soit la graine ») et rejoue depuis la mesure 1 : les autres groupes gardent
    /// le tirage de la graine.
    ///
    /// # Errors
    /// Indice inconnu, ou variante d'un autre groupe.
    pub fn force_session_variant(&mut self, group: &str, index: usize) -> Result<(), String> {
        self.generator.force_session_variant(group, index)?;
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
        Ok(())
    }

    /// Comme [`Self::force_session_variant`], par nom de variante.
    ///
    /// # Errors
    /// Nom inconnu dans le groupe.
    pub fn force_session_variant_named(&mut self, group: &str, name: &str) -> Result<(), String> {
        self.generator.force_session_variant_named(group, name)?;
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
        Ok(())
    }

    /// Change à chaud la variante nommée du groupe `group` à la frontière de chorus qui suit la
    /// tête de lecture, sans rejouer : voir [`TuneGenerator::force_session_variant_named_at`].
    /// Renvoie la mesure où le changement prend effet ; les mesures déjà composées à partir de
    /// celle-ci sont jetées (`take_pending_drop`) et recomposées par le prochain `generate_ahead`.
    ///
    /// # Errors
    /// Voir [`TuneGenerator::force_session_variant_named_at`] ; rien n'est alors changé.
    pub fn force_session_variant_named_at_boundary(
        &mut self,
        group: &str,
        name: &str,
    ) -> Result<usize, String> {
        let playhead_bar = self.playhead().0;
        let boundary = self.generator.force_session_variant_named_at(group, name, playhead_bar)?;
        self.recompose_from(boundary);
        Ok(boundary)
    }

    /// Retire au hasard les groupes d'habillage hors `keep_groups`, à la même frontière et sans
    /// rejouer : voir [`TuneGenerator::redraw_session_variants_at`]. Renvoie la mesure où le
    /// tirage prend effet.
    ///
    /// # Errors
    /// Voir [`TuneGenerator::redraw_session_variants_at`] ; rien n'est alors changé.
    pub fn redraw_session_variants(&mut self, keep_groups: &[String]) -> Result<usize, String> {
        let playhead_bar = self.playhead().0;
        let boundary = self.generator.redraw_session_variants_at(keep_groups, playhead_bar)?;
        self.recompose_from(boundary);
        Ok(boundary)
    }

    /// Jette les mesures composées à partir de `bar` pour les recomposer (nouvelle époque : les
    /// boîtes déjà postées sont périmées, voir `take_pending_drop`). Contrairement à
    /// [`Self::invalidate_future`], le générateur garde ses airs (mélodie, harmonie, graines) et
    /// sa RNG n'avance pas : seul ce que la session habille change. Les mesures d'avant `bar`,
    /// dont celle sous la tête de lecture, restent telles qu'elles sont.
    fn recompose_from(&mut self, bar: usize) {
        self.writehead.timeline.invalidate_from(bar);
        self.writehead.current_bar = self.writehead.current_bar.min(bar);
        self.bump_epoch(bar);
    }

    /// Rend tous les groupes au tirage de la graine et rejoue depuis la mesure 1.
    pub fn clear_session_variants(&mut self) {
        self.generator.clear_forced_session_variants();
        self.writehead.reset();
        self.clear_staged();
        self.seek(1);
    }

    /// Get the current session seed.
    pub fn session_seed(&self) -> u64 {
        self.session_seed
    }

    // === Parameter setters (called directly, no command queue) ===

    /// Tempo direct du jeu : désactive l'offset émotionnel et la rampe de set.
    pub fn set_bpm(&mut self, bpm: f32) {
        self.controls.set_bpm(bpm, &mut self.musical_params);
    }

    /// Rend le tempo aux émotions et à la rampe de set.
    pub fn reset_bpm(&mut self) {
        self.controls.reset_bpm(&mut self.musical_params);
    }

    pub fn set_time_signature(&mut self, numerator: usize, denominator: usize) {
        self.musical_params.time_signature = TimeSignature { numerator, denominator };
    }

    /// Set the swing ratio (clamped 0.5..=0.75). Takes effect on the next
    /// generated measure: the caller invalidates and regenerates ahead, like
    /// the other structural setters. Commande directe de l'hôte : le rapport gagne sur la
    /// courbe de swing selon le tempo du profil (`MusicalParams::swing_explicit`), pour toutes
    /// les pistes, jusqu'à `reset` ou au chargement d'un profil.
    pub fn set_swing_ratio(&mut self, ratio: f32) {
        self.musical_params.set_swing_ratio(ratio);
        self.musical_params.swing_explicit = true;
    }

    /// Rend le swing au profil (`ClearSwing`) : la courbe selon le tempo, ou le rapport de la
    /// variante de session ou du profil, décident de nouveau à la prochaine mesure générée
    /// (l'appelant invalide l'avenir, comme pour `set_swing_ratio`).
    pub fn clear_swing(&mut self) {
        let default_ratio = self.generator.tuning.profile.meter.default_swing_ratio;
        self.musical_params.clear_swing(default_ratio);
    }

    /// Applique les défauts du profil actif.
    fn apply_profile_defaults(&mut self) {
        let profile = &self.generator.tuning.profile;
        let meter = &profile.meter;
        self.musical_params.apply_profile_meter(profile);
        self.controls.reset_tempo(meter.default_bpm);
        self.musical_params.profile_mix = profile.mix.prepare(self.sample_rate);
        self.config.bpm = meter.default_bpm;
        self.config.steps = meter.steps_per_bar;
        self.config.pulses = usize::from(meter.pulse_spec().pulses_per_bar);
        self.generator.update_params(self.musical_params.clone());
        self.pending_program_changes.clear();
        self.pending_program_changes.extend(
            harmonium_audio::voice_manager::gm_programs_for_profile(
                &self.musical_params.profile_instruments,
            ),
        );
    }

    /// Installe atomiquement un profil validé et sélectionne son générateur.
    pub fn set_profile(&mut self, profile: harmonium_core::StyleProfile) -> Result<(), String> {
        profile.validate().map_err(|e| e.to_string())?;
        let mut tuning = self.generator.tuning.clone();
        tuning.profile = profile;
        self.set_tuning(tuning);
        // Un nouveau profil repart de la densité par défaut, comme de son tempo et de son swing.
        self.musical_params.reset_rhythm_density();
        self.invalidate_future();
        Ok(())
    }

    pub fn set_profile_id(&mut self, id: &str) -> Result<(), String> {
        let profile = harmonium_core::StyleProfile::named(id).map_err(|e| e.to_string())?;
        self.set_profile(profile)
    }

    pub fn set_percussion_density(&mut self, density: u8) {
        self.musical_params.set_percussion_density(density);
    }

    /// Énergie du style (0..1), audible après `invalidate_future`.
    pub fn set_intensity(&mut self, intensity: f32) {
        self.musical_params.set_intensity(intensity);
    }

    /// Densité de texture (0..1) appliquée par les courbes `density_*` du profil, audible après
    /// `invalidate_future`.
    pub fn set_rhythm_density(&mut self, density: f32) {
        self.musical_params.set_rhythm_density(density);
    }

    pub fn enable_rhythm(&mut self, e: bool) {
        self.musical_params.enable_rhythm = e;
    }
    pub fn enable_harmony(&mut self, e: bool) {
        self.musical_params.enable_harmony = e;
    }
    pub fn enable_melody(&mut self, e: bool) {
        self.musical_params.enable_melody = e;
    }

    /// Arrête la génération après le dernier tour de l'air courant (outro, P1-T11).
    pub fn set_end_after_tour(&mut self, e: bool) {
        self.musical_params.end_after_tour = e;
    }

    // === Instrument config ===

    pub fn set_instrument_lead(&mut self, config: harmonium_core::params::InstrumentConfig) {
        self.musical_params.instrument_lead = config;
    }

    pub fn set_instrument_bass(&mut self, config: harmonium_core::params::InstrumentConfig) {
        self.musical_params.instrument_bass = config;
    }

    // === Emotion mode ===

    pub fn use_emotion_mode(&mut self) {
        if !self.controls.is_emotion_mode() {
            log::info("MusicComposer: switched to Emotion mode");
        }
        self.controls.set_emotion_mode(true, &self.musical_params);
    }

    pub fn use_direct_mode(&mut self) {
        if self.controls.is_emotion_mode() {
            log::info("MusicComposer: switched to Direct mode");
        }
        self.controls.set_emotion_mode(false, &self.musical_params);
    }

    pub fn is_emotion_mode(&self) -> bool {
        self.controls.is_emotion_mode()
    }

    /// Only stores params — does NOT sync the generator: `invalidate_future()` or
    /// `invalidate_after_preview()` do it, so already-generated bars are preserved.
    pub fn set_emotions(&mut self, arousal: f32, valence: f32, density: f32, tension: f32) {
        self.controls.set_emotions(
            [arousal, valence, density, tension],
            &self.generator.tuning.profile,
            &mut self.musical_params,
        );
    }

    /// Les quatre axes qui jouent `[arousal, valence, density, tension]` : ceux commandés en mode
    /// émotion, sinon ceux des paramètres directs (ce que montre un pavé ou `state`).
    #[must_use]
    pub fn emotions(&self) -> [f32; 4] {
        self.controls.axes(&self.musical_params)
    }

    // === Writehead controls ===

    pub fn set_writehead_lookahead(&mut self, n: usize) {
        self.writehead.lookahead = n.max(4);
    }

    fn capture_recording_bar(&mut self) {
        let bar = self.playhead_bar();
        if let Some((measures, last_bar)) = &mut self.score_recording
            && *last_bar != Some(bar)
            && let Some(measure) = self.writehead.timeline.get_measure(bar)
        {
            let mut measure = measure.clone();
            measure.index = measures.len() + 1;
            measures.push(measure);
            *last_bar = Some(bar);
        }
    }

    /// Démarre la capture audio ou une partition de mesures complètes, hors callback.
    pub fn start_recording(
        &mut self,
        format: harmonium_core::events::RecordFormat,
        commands: &mut rtrb::Producer<crate::playback::PlaybackCommand>,
    ) -> Result<(), String> {
        use harmonium_core::events::{AudioRecordFormat, RecordFormat};
        let audio = match format {
            RecordFormat::Wav => AudioRecordFormat::Wav,
            RecordFormat::Midi => AudioRecordFormat::Midi,
            RecordFormat::MusicXml => {
                self.score_recording = Some((Vec::new(), None));
                return Ok(());
            }
        };
        commands
            .push(crate::playback::PlaybackCommand::StartRecording(audio))
            .map_err(|_| "file de commandes audio pleine".to_string())
    }

    /// Termine la capture ; MusicXML utilise uniquement l'export canonique de timeline.
    pub fn stop_recording(
        &mut self,
        format: harmonium_core::events::RecordFormat,
        commands: &mut rtrb::Producer<crate::playback::PlaybackCommand>,
        finished: &crate::FinishedRecordings,
    ) -> Result<(), String> {
        use harmonium_core::events::{AudioRecordFormat, RecordFormat};
        let audio = match format {
            RecordFormat::Wav => AudioRecordFormat::Wav,
            RecordFormat::Midi => AudioRecordFormat::Midi,
            RecordFormat::MusicXml => {
                if let Some((measures, _)) = self.score_recording.take() {
                    let mut score = harmonium_core::timeline::ScoreTimeline::new(measures.len());
                    for measure in measures {
                        score.push_measure(measure);
                    }
                    let xml = harmonium_core::timeline::timeline_to_musicxml_with_instruments(
                        &score,
                        "Harmonium Export",
                        &self.musical_params.instrument_lead,
                        &self.musical_params.instrument_bass,
                    );
                    finished
                        .lock()
                        .map_err(|e| e.to_string())?
                        .push((RecordFormat::MusicXml, xml.into_bytes()));
                }
                return Ok(());
            }
        };
        commands
            .push(crate::playback::PlaybackCommand::StopRecording(audio))
            .map_err(|_| "file de commandes audio pleine".to_string())
    }

    /// Apply a TuningParams to the generator (for style profile loading).
    pub fn set_tuning(&mut self, tuning: harmonium_core::tuning::TuningParams) {
        self.odin_selected.fill(None);
        #[cfg(feature = "odin")]
        {
            self.odin_last_morph = None;
        }
        self.musical_params.profile_id = Arc::from(tuning.profile.meta.id.as_str());
        self.musical_params.profile_instruments = tuning.profile.instruments;
        self.generator.update_tuning(tuning);
        self.apply_profile_defaults();
        self.check_host_resources();
    }

    /// Ressources chargées par l'hôte audio : le compositeur en tire les
    /// presets Odin morphés ([`Self::odin_patches`]) et vérifie ce que le
    /// profil désigne ([`Self::missing_resources`]). Sans elles (compositeur
    /// hors hôte audio), rien n'est vérifié ni morphé.
    pub fn set_host_resources(&mut self, resources: HostResources) {
        self.host_resources = Some(resources);
        self.check_host_resources();
    }

    /// Ressources que le profil actif désigne et que l'hôte n'a pas chargées.
    #[must_use]
    pub fn missing_resources(&self) -> &[MissingResource] {
        &self.missing
    }

    /// Presets Odin morphés par piste pour les émotions courantes, prêts à
    /// envoyer au callback (`PlaybackCommand::SetOdin`) : seul chemin du
    /// morphing, sur le thread principal.
    #[must_use]
    pub fn odin_patches(&self) -> OdinPatches {
        self.odin_patches_for_zones(self.selected_odin_zones())
    }

    fn odin_patches_for_zones(
        &self,
        zones: [Option<usize>; harmonium_core::timeline::TrackId::ALL.len()],
    ) -> OdinPatches {
        let Some(resources) = &self.host_resources else {
            return [None; harmonium_core::timeline::TrackId::ALL.len()];
        };
        let mut patches =
            resources.odin.patches_for_zones(&self.odin_specs(), self.controls.emotions(), zones);
        // G7e : les motifs de basse sont l'unique source de Legato musical.
        // Décision hors callback ; sans Legato, le preset et sa polyphonie
        // restent strictement inchangés. Aucun nom de profil ici.
        if let Some(patch) =
            &mut patches[usize::from(harmonium_core::timeline::TrackId::Bass.channel())]
        {
            patch.legato =
                self.generator.tuning.profile.accompaniment.as_ref().is_some_and(|accomp| {
                    accomp
                        .bass
                        .motifs
                        .iter()
                        .flat_map(|motif| &motif.notes)
                        .any(|note| note.legato && !note.tie)
                });
        }
        patches
    }

    /// Zones Odin en vigueur : celles du profil, une piste à la fois remplacée par la variante de
    /// session tirée. La variante se tire à la première mesure composée : avant elle, les zones
    /// sont celles du profil, et le `send_odin` suivant les remplace (un changement d'état est
    /// toujours renvoyé au callback).
    fn odin_specs(
        &self,
    ) -> std::borrow::Cow<
        '_,
        std::collections::BTreeMap<
            harmonium_core::timeline::TrackId,
            harmonium_core::odin::OdinTrackSpec,
        >,
    > {
        let profile = &self.generator.tuning.profile.odin;
        match self
            .generator
            .session()
            .map(harmonium_core::compose::SessionDraw::odin_overrides)
            .filter(|overrides| !overrides.is_empty())
        {
            Some(overrides) => {
                let mut specs = profile.clone();
                specs.extend(overrides.iter().map(|(track, spec)| (*track, spec.clone())));
                std::borrow::Cow::Owned(specs)
            }
            None => std::borrow::Cow::Borrowed(profile),
        }
    }

    fn selected_odin_zones(&self) -> [Option<usize>; harmonium_core::timeline::TrackId::ALL.len()] {
        let specs = self.odin_specs();
        harmonium_core::timeline::TrackId::ALL.map(|track| {
            specs.get(&track).map(|spec| {
                spec.select_zone(
                    self.controls.emotions(),
                    self.odin_selected[usize::from(track.channel())],
                )
            })
        })
    }

    #[cfg(feature = "odin")]
    pub(crate) fn set_odin_dispatch(&mut self, dispatch: harmonium_audio::odin_bank::OdinDispatch) {
        self.odin_dispatch = Some(dispatch);
    }

    /// Met à jour le morphing puis le dernier choix de zone, sans déplacer sa
    /// frontière. L'identité expédiée n'avance qu'après insertion réussie ; un
    /// fondu en cours diffère sa préparation jusqu'au prochain appel.
    pub fn send_odin(
        &mut self,
        commands: &mut rtrb::Producer<crate::playback::PlaybackCommand>,
    ) -> Result<(), String> {
        let zones = self.selected_odin_zones();
        let patches = self.odin_patches_for_zones(zones);
        #[cfg(not(feature = "odin"))]
        {
            commands
                .push(crate::playback::PlaybackCommand::SetOdin(patches))
                .map_err(|_| "file de commandes pleine pendant l'installation Odin".to_owned())?;
        }
        #[cfg(feature = "odin")]
        {
            let active_zones =
                self.odin_dispatch.as_ref().ok_or("transport Odin non initialisé")?.active_zones();
            let active = self.odin_patches_for_zones(active_zones);
            let dispatch = self.odin_dispatch.as_mut().expect("transport Odin vérifié");
            dispatch.reclaim();
            let morph = [active, patches];
            if self.odin_last_morph != Some(morph) {
                commands
                    .push(crate::playback::PlaybackCommand::MorphOdin(morph))
                    .map_err(|_| "file de commandes pleine pendant le morphing Odin".to_owned())?;
                self.odin_last_morph = Some(morph);
            }
            if commands.is_full() {
                return Err("file de commandes pleine pendant l'installation Odin".to_owned());
            }
            if let Some(update) = dispatch.prepare(patches).map_err(str::to_owned)? {
                commands.push(crate::playback::PlaybackCommand::SetOdin(update)).map_err(|_| {
                    "file de commandes pleine pendant l'installation Odin".to_owned()
                })?;
                dispatch.sent(&patches);
            }
        }
        self.odin_selected = zones;
        Ok(())
    }

    /// Journalise un avertissement pour chaque ressource désignée par le
    /// profil et absente de l'hôte : au chargement d'un profil, puis
    /// seulement quand l'absence change (pas de répétition à chaque réglage).
    fn check_host_resources(&mut self) {
        let Some(resources) = &self.host_resources else { return };
        let profile = &self.generator.tuning.profile;
        let missing = profile.missing_resources(resources);
        let same_profile = self.checked_profile == profile.meta.id;
        for resource in missing.iter().filter(|m| !(same_profile && self.missing.contains(m))) {
            log::warn(&format!("Profil « {} » : {resource}", profile.meta.id));
        }
        self.checked_profile.clone_from(&profile.meta.id);
        self.missing = missing;
    }

    /// Profil actif.
    pub fn profile(&self) -> &harmonium_core::StyleProfile {
        &self.generator.tuning.profile
    }

    /// Nombre de tours AABB joués par air (D11, `arrangement.tours_per_tune`).
    #[must_use]
    pub fn tours_per_tune(&self) -> usize {
        self.generator.tuning.profile.arrangement.tours_per_tune
    }

    /// Force le nombre de tours par air (D11) ; refuse une valeur hors `1..=MAX_TOURS`.
    pub fn set_tours_per_tune(&mut self, tours: usize) -> Result<(), String> {
        let mut tuning = self.generator.tuning.clone();
        tuning.profile.arrangement.tours_per_tune = tours;
        tuning.profile.arrangement.validate().map_err(|e| e.to_string())?;
        self.generator.update_tuning(tuning);
        Ok(())
    }

    /// Reset the RNG to a deterministic seed (for reproducible rendering).
    pub fn set_rng_seed(&mut self, seed: u64) {
        self.rng = ChaCha8Rng::seed_from_u64(seed);
    }

    /// Sync generator with current musical params (call after batch param changes).
    pub fn sync_generator(&mut self) {
        self.generator.update_params(self.musical_params.clone());
    }

    // === Getters for report building ===

    /// Current writehead position (next bar to generate).
    pub fn writehead_position(&self) -> usize {
        self.writehead.current_bar
    }

    /// Current playhead bar — the bar half of the shared packed transport
    /// position (written by PlaybackEngine).
    pub fn playhead_bar(&self) -> usize {
        unpack(self.transport_position.load(Ordering::Relaxed)).0
    }

    /// Get a reference to a measure from the timeline by bar index.
    pub fn timeline_measure(&self, bar: usize) -> Option<&harmonium_core::timeline::Measure> {
        self.writehead.timeline.get_measure(bar)
    }

    /// Retourne le plan et le rôle de la mesure 1-based `bar`.
    #[must_use]
    pub fn profile_bar_info(&self, bar: usize) -> Option<(TunePlan, BarRole)> {
        self.generator.bar_info(bar)
    }
    pub fn last_chord_name(&self) -> &ArrayString<64> {
        &self.last_chord_name
    }
    pub fn last_chord_root_offset(&self) -> i32 {
        self.last_chord_root_offset
    }
    pub fn last_chord_is_minor(&self) -> bool {
        self.last_chord_is_minor
    }
    pub fn bpm_override(&self) -> Option<f32> {
        self.controls.bpm_override()
    }
    pub fn emotion_mapped_bpm(&self) -> f32 {
        self.controls.emotion_mapped_bpm()
    }
    /// Tempo de composition publié dans les snapshots : le tempo nominal que la variante de
    /// session tirée donne au profil, sinon celui des émotions ; jamais le tempo direct de l'hôte.
    fn composition_bpm(&self) -> f32 {
        self.generator
            .session()
            .and_then(harmonium_core::compose::SessionDraw::tempo)
            .unwrap_or_else(|| self.controls.emotion_mapped_bpm())
    }
    /// Variantes de session tirées pour la graine courante (une par groupe), une fois les
    /// premières mesures générées ; vide sans `[[session.variants]]` dans le profil.
    pub fn session_variants(&self) -> &[harmonium_core::compose::DrawnVariant] {
        self.generator.session().map_or(&[], harmonium_core::compose::SessionDraw::variants)
    }
    pub fn musical_params(&self) -> &MusicalParams {
        &self.musical_params
    }
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }
}
