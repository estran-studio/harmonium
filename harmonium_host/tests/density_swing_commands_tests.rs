//! Commandes `SetDensity` (E17) et `ClearSwing` (E20) de `harmonium_training` (spec 018).
//!
//! Tout passe par l'hôte vivant (`LiveHost::detached` : `apply`, `pump`) et par les
//! `MeasureSnapshot` publiés, comme l'application : jamais par l'état du compositeur.
//!
//! - `SetDensity(d)` change les attaques par mesure des pistes que les courbes `density_*` du
//!   profil pilotent, audible à la mesure suivante, sans toucher à l'intensité ni passer en mode
//!   émotions ; `SetStyleProfile` et `Reset` rendent la densité par défaut.
//! - `ClearSwing` rend au profil le swing qu'un `SetSwing` imposait : les mesures recomposées
//!   sont celles d'une séance qui n'a jamais reçu `SetSwing`, à graine égale.

// Les préparations fallibles sont des assertions de test, jamais du code temps réel.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::{collections::BTreeMap, time::Instant};

use harmonium::{LiveHost, playback::PlaybackEngine};
use harmonium_core::{EngineCommand, MeasureSnapshot, StyleProfile};

const SAMPLE_RATE: f64 = 8000.0;
const SEED: u64 = 42;
/// Mesures comparées : au-delà de l'entrée des pistes des styles à airs.
const BARS: usize = 24;

const CHORDS: u8 = 1;
const BASS: u8 = 2;
const PERCUSSION: [u8; 2] = [3, 4];

fn profile(id: &str) -> StyleProfile {
    let mut profile = StyleProfile::named(id).expect("profil intégré");
    // Les ornements et la performance ajoutent des attaques : isoler l'effet de la commande.
    profile.performance = Default::default();
    profile.ornaments = Default::default();
    profile
}

struct Rig {
    host: LiveHost,
    audio: PlaybackEngine,
    /// Dernier snapshot publié par mesure : la vérité du compositeur.
    snapshots: BTreeMap<usize, MeasureSnapshot>,
}

impl Rig {
    fn new() -> Self {
        let (mut host, audio) =
            LiveHost::detached(None, None, &[], SAMPLE_RATE).expect("hôte sans périphérique");
        host.apply(EngineCommand::SetWriteheadLookahead(BARS)).unwrap();
        Self { host, audio, snapshots: BTreeMap::new() }
    }

    /// Démarrage de l'application : profil, tempo, graine, retour à la mesure 1.
    fn start(style: &str, bpm: f32, commands: &[EngineCommand]) -> Self {
        let mut rig = Self::new();
        rig.host.apply(EngineCommand::SetStyleProfile(Box::new(profile(style)))).unwrap();
        rig.host.apply(EngineCommand::SetBpm(bpm)).unwrap();
        for command in commands {
            rig.host.apply(command.clone()).unwrap();
        }
        rig.host.apply(EngineCommand::SetSeed(SEED)).unwrap();
        rig.host.apply(EngineCommand::Seek(1)).unwrap();
        rig.pump();
        rig
    }

    fn pump(&mut self) {
        for snapshot in self.host.pump() {
            self.snapshots.insert(snapshot.index, snapshot);
        }
    }

    fn render(&mut self, frames: usize) {
        let mut buffer = vec![0.0; frames * 2];
        self.audio.process_buffer(&mut buffer, 2, Instant::now());
    }

    /// Joue jusqu'à ce que le transport entre dans la mesure `bar`.
    fn play_until_bar(&mut self, bar: usize) {
        let reached = (0..4_000_000usize).any(|frame| {
            if frame % 64 == 0 {
                self.pump();
            }
            self.render(1);
            self.host.transport_position().bar >= bar
        });
        assert!(reached, "mesure {bar} jamais atteinte");
    }

    /// Attaques de chaque mesure de `bars`, pour les pistes `tracks`.
    fn attacks(&self, bars: std::ops::RangeInclusive<usize>, tracks: &[u8]) -> Vec<usize> {
        bars.map(|bar| {
            self.snapshots[&bar].notes.iter().filter(|n| tracks.contains(&n.track)).count()
        })
        .collect()
    }

    /// Contenu exact de la mesure `bar` : notes, tempo, grille de swing.
    fn bar(&self, bar: usize) -> String {
        let s = &self.snapshots[&bar];
        format!("{:?}|{}|{}|{}", s.notes, s.tempo, s.swing_ratio, s.chord_name)
    }

    fn bars(&self, bars: std::ops::RangeInclusive<usize>) -> Vec<String> {
        bars.map(|bar| self.bar(bar)).collect()
    }
}

fn total(attacks: &[usize]) -> usize {
    attacks.iter().sum()
}

// ─── E17 : SetDensity ───

/// Attaques de comping, de basse et de percussion sur `BARS` mesures, à la densité `density`.
fn density_attacks(style: &str, density: f32) -> [usize; 3] {
    let rig = Rig::start(style, 120.0, &[EngineCommand::SetDensity(density)]);
    [
        total(&rig.attacks(1..=BARS, &[CHORDS])),
        total(&rig.attacks(1..=BARS, &[BASS])),
        total(&rig.attacks(1..=BARS, &PERCUSSION)),
    ]
}

#[test]
fn la_densite_fournie_ne_baisse_aucune_piste_et_monte_celles_que_le_profil_pilote() {
    // Profils représentatifs : courbes de comping et de percussion (reel, valse), percussion
    // seule (rock, soul), pistes sous seuil de densité (jeu), courbes plates (funk).
    let pilotes = [
        ("reel_quebecois", "comping et percussion"),
        ("valse_quebecoise", "comping et percussion"),
        ("gmd_rock", "percussion"),
        ("gmd_soul", "percussion"),
    ];
    for (style, pilote) in pilotes {
        let sparse = density_attacks(style, 0.0);
        let dense = density_attacks(style, 1.0);
        for (piste, (low, high)) in sparse.iter().zip(&dense).enumerate() {
            assert!(
                high >= low,
                "{style} ({pilote}) : piste {piste}, {high} attaques à la densité 1 contre {low} à 0"
            );
        }
        assert!(
            total(&dense) > total(&sparse),
            "{style} ({pilote}) : la densité doit se faire entendre, {dense:?} contre {sparse:?}"
        );
    }
}

/// Les 33 profils distribués : la densité fournie ne baisse aucune piste (comping, basse,
/// percussion). Le tableau des profils où elle ne change rien (le front masque alors Densité)
/// s'imprime avec `--nocapture`.
#[test]
fn la_densite_fournie_ne_baisse_aucune_piste_sur_les_profils_distribues() {
    let mut sans_effet = Vec::new();
    let mut plus_dense = 0;
    for distributed in StyleProfile::distributed() {
        let style = distributed.meta.id.as_str();
        let sparse = density_attacks(style, 0.0);
        let dense = density_attacks(style, 1.0);
        for (piste, (low, high)) in sparse.iter().zip(&dense).enumerate() {
            assert!(
                high >= low,
                "{style} : piste {piste}, {high} attaques à la densité 1 contre {low} à 0"
            );
        }
        if dense == sparse {
            sans_effet.push(style);
        } else {
            plus_dense += 1;
        }
        println!("{style}: accords/basse/percussion {sparse:?} -> {dense:?}");
    }
    println!("sans effet ({}): {sans_effet:?}", sans_effet.len());
    assert!(plus_dense > 0, "la densité doit se faire entendre sur au moins un profil");
}

#[test]
fn une_densite_sur_un_profil_aux_courbes_plates_ne_change_rien() {
    // `gmd_funk` : `density_chords`, `density_percussion` plates et aucun seuil de piste.
    assert_eq!(density_attacks("gmd_funk", 1.0), density_attacks("gmd_funk", 0.0));
}

#[test]
fn la_densite_en_pleine_lecture_ne_recompose_que_les_mesures_a_venir() {
    let style = "reel_quebecois";
    let from_start = Rig::start(style, 120.0, &[EngineCommand::SetDensity(1.0)]);
    let neutral = Rig::start(style, 120.0, &[]);

    let mut live = Rig::start(style, 120.0, &[]);
    live.play_until_bar(3);
    let playhead = live.host.transport_position().bar;
    live.host.apply(EngineCommand::SetDensity(1.0)).unwrap();
    live.pump();

    // La mesure sous la tête et les précédentes gardent leur contenu…
    assert_eq!(live.bars(1..=playhead), neutral.bars(1..=playhead));
    // …les suivantes sont celles d'une séance qui avait la densité dès le départ.
    assert_eq!(live.bars(playhead + 1..=BARS), from_start.bars(playhead + 1..=BARS));
    assert_ne!(
        live.bars(playhead + 1..=BARS),
        neutral.bars(playhead + 1..=BARS),
        "la densité 1 doit changer le contenu à venir"
    );
}

#[test]
fn la_densite_ne_touche_pas_a_l_intensite() {
    let style = "gmd_rock";
    // Densité au point neutre : aucune mesure ne change, l'intensité posée avant reste posée.
    let intensity_only = Rig::start(style, 120.0, &[EngineCommand::SetIntensity(0.2)]);
    let both = Rig::start(
        style,
        120.0,
        &[EngineCommand::SetIntensity(0.2), EngineCommand::SetDensity(0.5)],
    );
    assert_eq!(both.bars(1..=BARS), intensity_only.bars(1..=BARS));
    // Et l'ordre des deux commandes est sans effet : aucune n'écrit l'autre.
    let one = Rig::start(
        style,
        120.0,
        &[EngineCommand::SetIntensity(0.2), EngineCommand::SetDensity(1.0)],
    );
    let other = Rig::start(
        style,
        120.0,
        &[EngineCommand::SetDensity(1.0), EngineCommand::SetIntensity(0.2)],
    );
    assert_eq!(one.bars(1..=BARS), other.bars(1..=BARS));
}

#[test]
fn la_densite_est_bornee_et_une_valeur_non_finie_revient_au_neutre() {
    let style = "gmd_rock";
    let bars = |commands: &[EngineCommand]| Rig::start(style, 120.0, commands).bars(1..=BARS);
    assert_eq!(bars(&[EngineCommand::SetDensity(7.0)]), bars(&[EngineCommand::SetDensity(1.0)]));
    assert_eq!(bars(&[EngineCommand::SetDensity(-3.0)]), bars(&[EngineCommand::SetDensity(0.0)]));
    assert_eq!(bars(&[EngineCommand::SetDensity(f32::NAN)]), bars(&[]));
}

#[test]
fn un_profil_ou_un_reset_rendent_la_densite_par_defaut() {
    let style = "reel_quebecois";
    let neutral = Rig::start(style, 120.0, &[]);
    assert_ne!(
        Rig::start(style, 120.0, &[EngineCommand::SetDensity(1.0)]).bars(1..=BARS),
        neutral.bars(1..=BARS),
        "la densité 1 doit se faire entendre pour que le test porte"
    );

    // `SetStyleProfile` après la densité : le profil repart de la densité par défaut.
    let mut rig = Rig::new();
    rig.host.apply(EngineCommand::SetDensity(1.0)).unwrap();
    rig.host.apply(EngineCommand::SetStyleProfile(Box::new(profile(style)))).unwrap();
    rig.host.apply(EngineCommand::SetBpm(120.0)).unwrap();
    rig.host.apply(EngineCommand::SetSeed(SEED)).unwrap();
    rig.host.apply(EngineCommand::Seek(1)).unwrap();
    rig.pump();
    assert_eq!(rig.bars(1..=BARS), neutral.bars(1..=BARS));

    // `Reset` rend les défauts du profil actif, densité comprise, à graine égale.
    let reference = Rig::start(style, 120.0, &[]);
    let mut rig = Rig::start(style, 120.0, &[EngineCommand::SetDensity(0.0)]);
    rig.host.apply(EngineCommand::SetBpm(120.0)).unwrap();
    rig.host.apply(EngineCommand::Reset).unwrap();
    rig.host.apply(EngineCommand::SetBpm(120.0)).unwrap();
    rig.host.apply(EngineCommand::SetSeed(SEED)).unwrap();
    rig.host.apply(EngineCommand::Seek(1)).unwrap();
    rig.pump();
    assert_eq!(rig.bars(1..=BARS), reference.bars(1..=BARS));
}

// ─── E20 : ClearSwing ───

/// Rapport de swing de la grille de la mesure 1, séance au tempo `bpm`.
fn grid_swing(style: &str, bpm: f32, commands: &[EngineCommand]) -> f32 {
    Rig::start(style, bpm, commands).snapshots[&1].swing_ratio
}

#[test]
fn la_courbe_du_profil_suit_le_tempo_sans_swing_impose_et_cede_a_setswing() {
    let style = "wjazzd_swing";
    let slow = grid_swing(style, 120.0, &[]);
    let fast = grid_swing(style, 220.0, &[]);
    assert!(
        slow > fast + 0.03,
        "le swing du profil doit se détendre avec le tempo : {slow} à 120, {fast} à 220"
    );

    let imposed = [EngineCommand::SetSwing(0.66)];
    assert!((grid_swing(style, 120.0, &imposed) - 0.66).abs() < 1e-6);
    assert!((grid_swing(style, 220.0, &imposed) - 0.66).abs() < 1e-6);
}

#[test]
fn clearswing_rend_la_courbe_du_profil_a_graine_egale() {
    for (style, bpm) in
        [("wjazzd_swing", 220.0), ("gmd_jazz_waltz", 160.0), ("reel_quebecois", 200.0)]
    {
        let never = Rig::start(style, bpm, &[]);
        let cleared =
            Rig::start(style, bpm, &[EngineCommand::SetSwing(0.66), EngineCommand::ClearSwing]);
        assert_eq!(cleared.bars(1..=BARS), never.bars(1..=BARS), "{style} à {bpm}");
    }
}

#[test]
fn clearswing_en_pleine_lecture_rend_la_courbe_sans_seek() {
    let style = "wjazzd_swing";
    let never = Rig::start(style, 220.0, &[]);
    let imposed = Rig::start(style, 220.0, &[EngineCommand::SetSwing(0.66)]);
    assert_ne!(
        imposed.bars(1..=BARS),
        never.bars(1..=BARS),
        "le swing imposé doit différer de la courbe pour que le test porte"
    );

    let mut live = Rig::start(style, 220.0, &[EngineCommand::SetSwing(0.66)]);
    live.play_until_bar(3);
    let playhead = live.host.transport_position().bar;
    live.host.apply(EngineCommand::ClearSwing).unwrap();
    live.pump();

    // La mesure sous la tête garde le swing imposé ; les suivantes retrouvent la courbe.
    assert_eq!(live.bars(1..=playhead), imposed.bars(1..=playhead));
    assert_eq!(live.bars(playhead + 1..=BARS), never.bars(playhead + 1..=BARS));
    assert!(live.host.transport_position().bar >= playhead, "la lecture n'a pas été repositionnée");
}

#[test]
fn un_profil_installe_sans_setswing_rend_deja_la_courbe() {
    let style = "wjazzd_swing";
    let never = Rig::start(style, 220.0, &[]);

    let mut rig = Rig::new();
    rig.host.apply(EngineCommand::SetSwing(0.66)).unwrap();
    rig.host.apply(EngineCommand::SetStyleProfile(Box::new(profile(style)))).unwrap();
    rig.host.apply(EngineCommand::SetBpm(220.0)).unwrap();
    rig.host.apply(EngineCommand::SetSeed(SEED)).unwrap();
    rig.host.apply(EngineCommand::Seek(1)).unwrap();
    rig.pump();
    assert_eq!(rig.bars(1..=BARS), never.bars(1..=BARS));
}

#[test]
fn clearswing_sans_courbe_rend_le_rapport_de_la_variante_ou_du_profil() {
    // `reel_quebecois` n'a pas de courbe : son rapport est celui que la graine tire (variante de
    // session) ou, à défaut, celui du profil.
    let style = "reel_quebecois";
    let never = grid_swing(style, 200.0, &[]);
    let imposed = grid_swing(style, 200.0, &[EngineCommand::SetSwing(0.7)]);
    let cleared =
        grid_swing(style, 200.0, &[EngineCommand::SetSwing(0.7), EngineCommand::ClearSwing]);
    assert!((imposed - 0.7).abs() < 1e-6);
    assert!((cleared - never).abs() < 1e-6, "{cleared} au lieu de {never}");
}

#[test]
fn clearswing_sans_setswing_ne_change_rien() {
    let style = "wjazzd_swing";
    let never = Rig::start(style, 200.0, &[]);
    let cleared = Rig::start(style, 200.0, &[EngineCommand::ClearSwing]);
    assert_eq!(cleared.bars(1..=BARS), never.bars(1..=BARS));
}
