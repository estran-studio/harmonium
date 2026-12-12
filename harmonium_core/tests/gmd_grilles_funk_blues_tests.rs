//! 021/G1 : le groupe de session `grille` de `gmd_funk` et de `gmd_blues_shuffle` règle les étiquettes d'harmonie ; chaque chorus tire sa boucle
//! parmi celles que la variante nomme (principe VI : observé dans le flux de `MeasureSnapshot`).
//!
//! Les attendus sont écrits en clair, par la forme de la grille et non par sa position dans le profil :
//! - blues, variante `classique` : accords de septième de dominante sur I, IV et V seulement, tierce majeure à la mesure 1 ; `jazz` : un IIm
//!   (fondamentale 2) à la mesure 9 ; `mineur` : tierce mineure à la mesure 1 ;
//! - funk, variantes `vamp` et `pont` : les huit premières mesures n'ont jamais plus de deux accords distincts (un vamp) ; `mobile` : la plupart
//!   des chorus en ont au moins trois (un accord par mesure ou par deux mesures).
use std::collections::BTreeSet;

use harmonium_core::{
    StyleProfile, TuningParams, compose::TuneGenerator, params::MusicalParams,
    report::MeasureSnapshot,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const CHORUSES: usize = 4;
const SEEDS: u64 = 12;

fn chorus_flows(
    id: &str,
    bars: usize,
    variant: &str,
    seed: u64,
) -> TestResult<Vec<MeasureSnapshot>> {
    let p = StyleProfile::named(id)?;
    let params = MusicalParams {
        bpm: p.meter.default_bpm,
        time_signature: p.meter.time_signature,
        swing_ratio: p.meter.default_swing_ratio,
        harmony_valence: p.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: 1,
        ..Default::default()
    };
    let mut g = TuneGenerator::new(params, TuningParams { profile: p });
    g.force_session_variant_named("grille", variant)?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Ok((1..=bars * CHORUSES)
        .map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, &mut rng)))
        .collect())
}

/// Fondamentale (demi-tons au-dessus de la tonique) du premier accord de chaque mesure.
fn first_roots(flow: &[MeasureSnapshot]) -> Vec<i32> {
    flow.iter().map(|s| s.chord_root_offset.rem_euclid(12)).collect()
}

fn exposed(id: &str) -> TestResult<(Vec<String>, BTreeSet<String>)> {
    let p = StyleProfile::named(id)?;
    let names =
        p.session.variants.iter().filter(|v| v.group == "grille").map(|v| v.name.clone()).collect();
    Ok((p.session.exposed.clone(), names))
}

#[test]
fn le_groupe_grille_est_expose_et_chaque_variante_regle_l_harmonie() -> TestResult {
    for (id, names) in [
        ("gmd_funk", ["mobile", "pont", "vamp"]),
        ("gmd_blues_shuffle", ["classique", "jazz", "mineur"]),
    ] {
        let (exposed, found) = exposed(id)?;
        assert_eq!(exposed, ["grille"], "{id}");
        assert_eq!(found, names.iter().map(|n| (*n).to_owned()).collect(), "{id}");
        let p = StyleProfile::named(id)?;
        assert!(
            p.session
                .variants
                .iter()
                .filter(|v| v.group == "grille")
                .all(|v| !v.harmony.is_empty()),
            "{id} : chaque variante de `grille` nomme des étiquettes d'harmonie"
        );
    }
    Ok(())
}

#[test]
fn le_blues_tire_sa_forme_dans_les_boucles_de_la_variante() -> TestResult {
    const BARS: usize = 12;
    let mut changed = false;
    for seed in 1..=SEEDS {
        for variant in ["classique", "jazz", "mineur"] {
            let flow = chorus_flows("gmd_blues_shuffle", BARS, variant, seed)?;
            let roots = first_roots(&flow);
            let mut forms = BTreeSet::new();
            for chorus in 0..CHORUSES {
                let bars = &roots[chorus * BARS..(chorus + 1) * BARS];
                forms.insert(bars.to_vec());
                let first = &flow[chorus * BARS].chord_changes[0].context;
                let minor = first.pitch_classes.contains(&((first.root_pc + 3) % 12));
                match variant {
                    "classique" => {
                        assert!(
                            !minor,
                            "{variant} graine {seed} chorus {chorus} : tonique mineure"
                        );
                        assert!(
                            bars.iter().all(|r| [0, 5, 7].contains(r)),
                            "{variant} graine {seed} chorus {chorus} : {bars:?} hors de I, IV, V"
                        );
                    }
                    "jazz" => {
                        assert!(
                            !minor,
                            "{variant} graine {seed} chorus {chorus} : tonique mineure"
                        );
                        assert_eq!(
                            bars[8], 2,
                            "{variant} graine {seed} chorus {chorus} : mesure 9 sans IIm"
                        );
                    }
                    _ => {
                        assert!(minor, "{variant} graine {seed} chorus {chorus} : tonique majeure")
                    }
                }
            }
            changed |= forms.len() > 1;
        }
    }
    assert!(changed, "aucune graine ne change de forme d'un chorus au suivant");
    Ok(())
}

#[test]
fn le_funk_tire_vamp_ou_grille_mobile_selon_la_variante() -> TestResult {
    const BARS: usize = 16;
    let distinct_first_eight = |roots: &[i32], chorus: usize| -> usize {
        roots[chorus * BARS..chorus * BARS + 8].iter().collect::<BTreeSet<_>>().len()
    };
    let mut mobile_choruses = 0;
    let mut changed = false;
    for seed in 1..=SEEDS {
        for variant in ["vamp", "pont", "mobile"] {
            let flow = chorus_flows("gmd_funk", BARS, variant, seed)?;
            let roots = first_roots(&flow);
            let mut forms = BTreeSet::new();
            for chorus in 0..CHORUSES {
                forms.insert(roots[chorus * BARS..(chorus + 1) * BARS].to_vec());
                let distinct = distinct_first_eight(&roots, chorus);
                if variant == "mobile" {
                    mobile_choruses += usize::from(distinct >= 3);
                } else {
                    assert!(
                        distinct <= 2,
                        "{variant} graine {seed} chorus {chorus} : {distinct} accords distincts sur les huit premières mesures"
                    );
                }
            }
            changed |= forms.len() > 1;
        }
    }
    assert!(
        mobile_choruses * 2 > SEEDS as usize * CHORUSES,
        "variante mobile : {mobile_choruses} chorus mobiles sur {}",
        SEEDS as usize * CHORUSES
    );
    assert!(changed, "aucune graine ne change de grille d'un chorus au suivant");
    Ok(())
}
