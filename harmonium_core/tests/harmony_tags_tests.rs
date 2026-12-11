//! 021/H2 : étiquettes d'harmonie (`harmony = [{ tag, weight }]`) d'une variante de session et d'un
//! chorus d'arc, observées dans le flux de `MeasureSnapshot` (principe VI).
//!
//! La fixture `grille_arc_chorus` (blues de douze mesures, quatre chorus) reçoit des boucles d'une
//! seule harmonie (un accord sur la partie entière) pour que le premier accord de chaque chorus
//! identifie la boucle tirée : étiquette `a` (fondamentales 0 et 5), étiquette `b` (7 et 2) et une
//! boucle générée étiquetée `g` (fondamentale 9).
use std::collections::BTreeSet;

use harmonium_core::{
    StyleProfile, TuningParams, compose::TuneGenerator, params::MusicalParams,
    report::MeasureSnapshot,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLUES: usize = 12;
const CHORUSES: usize = 4;

fn fixture() -> TestResult<StyleProfile> {
    Ok(StyleProfile::load(format!(
        "{}/../tests/fixtures/profiles/grille_arc_chorus",
        env!("CARGO_MANIFEST_DIR")
    ))?)
}

fn parse(text: &str) -> TestResult<toml::Value> {
    Ok(toml::from_str::<toml::Table>(text)?.into())
}

fn set(v: &mut toml::Value, path: &[&str], value: toml::Value) -> TestResult {
    let (last, parents) = path.split_last().ok_or("chemin vide")?;
    let mut table = v;
    for key in parents {
        table = table.get_mut(*key).ok_or_else(|| format!("section {key} absente"))?;
    }
    table.as_table_mut().ok_or("table")?.insert((*last).into(), value);
    Ok(())
}

/// Même profil après `change` sur son arbre TOML.
fn edited(
    p: &StyleProfile,
    change: impl FnOnce(&mut toml::Value) -> TestResult,
) -> TestResult<StyleProfile> {
    let mut value: toml::Value = toml::from_str(&p.to_toml()?)?;
    change(&mut value)?;
    Ok(StyleProfile::from_toml(&toml::to_string(&value)?)?)
}

fn one_chord(root: u8, quality: &str, tag: Option<&str>) -> String {
    let tag = tag.map_or_else(String::new, |tag| format!(", tag = \"{tag}\""));
    format!(
        "{{ weight = 1{tag}, chords = [{{ semitones = {root}, quality = \"{quality}\", steps = 192 }}] }}"
    )
}

/// Partie `Blues` : quatre boucles écrites (`a`, `a`, `b`, `b`) et une boucle générée (`g`) ;
/// `tagged = false` retire les étiquettes (mêmes boucles, mêmes poids).
fn bank(tagged: bool) -> TestResult<toml::Value> {
    let tag = |tag| tagged.then_some(tag);
    let generated_tag = if tagged { ", tag = \"g\"" } else { "" };
    parse(&format!(
        "kind = \"chord_loop\"\nloops = [{}, {}, {}, {}]\ngenerated = [{{ weight = 1{generated_tag}, \
         count = 1, qualities = [\"m\"], motion = {{ kind = \"chromatic\" }}, start = 9 }}]",
        one_chord(0, "7", tag("a")),
        one_chord(5, "7", tag("a")),
        one_chord(7, "m7", tag("b")),
        one_chord(2, "m7", tag("b")),
    ))
}

const SESSION_A: &str = r#"
[[variants]]
name = "a"
harmony = [{ tag = "a" }]
"#;

fn profile(tagged: bool, session: Option<&str>, arc: Option<&str>) -> TestResult<StyleProfile> {
    edited(&fixture()?, |v| {
        set(v, &["harmony", "parts", "Blues"], bank(tagged)?)?;
        if let Some(session) = session {
            set(v, &["session"], parse(session)?)?;
        }
        if let Some(arc) = arc {
            set(v, &["arc"], parse(arc)?)?;
        }
        Ok(())
    })
}

fn generator(p: &StyleProfile) -> TestResult<TuneGenerator> {
    p.validate()?;
    let params = MusicalParams {
        bpm: p.meter.default_bpm,
        time_signature: p.meter.time_signature,
        swing_ratio: p.meter.default_swing_ratio,
        harmony_valence: p.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: 1,
        ..Default::default()
    };
    Ok(TuneGenerator::new(params, TuningParams { profile: p.clone() }))
}

fn stream(p: &StyleProfile, seed: u64, bars: usize) -> TestResult<Vec<MeasureSnapshot>> {
    let mut g = generator(p)?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Ok((1..=bars)
        .map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, &mut rng)))
        .collect())
}

/// Fondamentale du premier accord de chaque chorus.
fn roots(flow: &[MeasureSnapshot]) -> Vec<i32> {
    (0..CHORUSES).map(|n| flow[n * BLUES].chord_root_offset).collect()
}

/// Toutes les mesures d'un chorus portent l'accord de la boucle tirée : une seule harmonie.
fn assert_one_loop_per_chorus(flow: &[MeasureSnapshot], seed: u64) {
    for n in 0..CHORUSES {
        let chorus = &flow[n * BLUES..(n + 1) * BLUES];
        assert!(
            chorus.iter().all(|s| s.chord_root_offset == chorus[0].chord_root_offset),
            "seed {seed}, chorus {} : plusieurs boucles dans un chorus",
            n + 1
        );
    }
}

const A: [i32; 2] = [0, 5];
const B: [i32; 2] = [7, 2];

#[test]
fn la_session_restreint_la_boucle_a_ses_etiquettes_et_chaque_chorus_tire_la_sienne() -> TestResult {
    let p = profile(true, Some(SESSION_A), None)?;
    let mut seen = BTreeSet::new();
    let mut changes = 0;
    for seed in 1..=16 {
        let flow = stream(&p, seed, CHORUSES * BLUES)?;
        assert_one_loop_per_chorus(&flow, seed);
        let r = roots(&flow);
        assert!(r.iter().all(|root| A.contains(root)), "seed {seed} : {r:?} hors de `a`");
        seen.extend(r.iter().copied());
        changes += r.windows(2).filter(|w| w[0] != w[1]).count();
    }
    assert_eq!(seen, A.into_iter().collect(), "les deux boucles de `a` sonnent");
    assert!(changes >= 8, "la boucle change d'un chorus au suivant {changes} fois sur 48");
    Ok(())
}

#[test]
fn l_arc_passe_devant_la_session() -> TestResult {
    let arc = r#"
[[stages]]
choruses = 1
variants = [{ harmony = [{ tag = "b" }] }]
[[stages]]
choruses = 3
variants = [{ intensity = 1.0 }]
"#;
    let p = profile(true, Some(SESSION_A), Some(arc))?;
    for seed in 1..=8 {
        let r = roots(&stream(&p, seed, CHORUSES * BLUES)?);
        assert!(B.contains(&r[0]), "seed {seed} : l'exposition joue `b`, pas {r:?}");
        assert!(
            r[1..].iter().all(|root| A.contains(root)),
            "seed {seed} : la session joue `a` : {r:?}"
        );
    }
    Ok(())
}

#[test]
fn les_poids_des_etiquettes_et_la_boucle_generee_concourent() -> TestResult {
    let session = r#"
[[variants]]
harmony = [{ tag = "b", weight = 1 }, { tag = "g", weight = 6 }]
"#;
    let p = profile(true, Some(session), None)?;
    let mut generated = 0;
    let mut total = 0;
    for seed in 1..=16 {
        for root in roots(&stream(&p, seed, CHORUSES * BLUES)?) {
            assert!(B.contains(&root) || root == 9, "seed {seed} : {root} hors de `b` et `g`");
            generated += usize::from(root == 9);
            total += 1;
        }
    }
    // Poids 6 contre 2 × 1 : la boucle générée porte la majorité des tirages.
    assert!(generated * 2 > total, "{generated} chorus sur {total} jouent la boucle générée");
    assert!(generated < total, "les boucles de `b` concourent aussi");
    Ok(())
}

#[test]
fn le_tirage_par_chorus_se_rejoue_a_l_identique_apres_un_seek() -> TestResult {
    let p = profile(true, Some(SESSION_A), None)?;
    let first = stream(&p, 5, CHORUSES * BLUES)?;
    assert_eq!(format!("{first:?}"), format!("{:?}", stream(&p, 5, CHORUSES * BLUES)?));
    let mut g = generator(&p)?;
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    for bar in 1..=2 * BLUES {
        g.generate_measure(bar, &mut rng);
    }
    g.reset_to_initial();
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    let replay: Vec<_> = (1..=3 * BLUES)
        .map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, &mut rng)))
        .collect();
    assert_eq!(format!("{replay:?}"), format!("{:?}", &first[..3 * BLUES]));
    Ok(())
}

const SESSION_WITHOUT_TAGS: &str = "[[variants]]\nname = \"a\"";

#[test]
fn sans_etiquettes_d_harmonie_le_flux_est_celui_d_un_profil_sans_tag() -> TestResult {
    // Même session (son tirage consomme le RNG), boucles avec ou sans étiquette : aucune
    // étiquette d'harmonie en vigueur, donc le flux d'avant.
    let plain = profile(false, Some(SESSION_WITHOUT_TAGS), None)?;
    let tagged = profile(true, Some(SESSION_WITHOUT_TAGS), None)?;
    for seed in 1..=8 {
        assert_eq!(
            format!("{:?}", stream(&plain, seed, CHORUSES * BLUES)?),
            format!("{:?}", stream(&tagged, seed, CHORUSES * BLUES)?),
            "seed {seed}"
        );
    }
    Ok(())
}

#[test]
fn une_etiquette_d_harmonie_inconnue_est_refusee_avec_son_chemin() -> TestResult {
    let session = "[[variants]]\nname = \"x\"\nharmony = [{ tag = \"absent\" }]";
    let error = profile(true, Some(session), None)
        .and_then(|p| p.validate().map_err(Into::into))
        .err()
        .ok_or("étiquette de session acceptée")?;
    assert!(error.to_string().contains("session.variants[0].harmony[0].tag"), "{error}");
    let arc = "[[stages]]\nchoruses = 1\nvariants = [{ harmony = [{ tag = \"absent\" }] }]";
    let error = profile(true, None, Some(arc))
        .and_then(|p| p.validate().map_err(Into::into))
        .err()
        .ok_or("étiquette d'arc acceptée")?;
    assert!(error.to_string().contains("harmony[0].tag"), "{error}");
    Ok(())
}

#[test]
fn deux_groupes_ne_reglent_pas_les_etiquettes_d_harmonie() -> TestResult {
    let session = r#"
[[variants]]
group = "un"
harmony = [{ tag = "a" }]
[[variants]]
group = "deux"
harmony = [{ tag = "b" }]
"#;
    let error = profile(true, Some(session), None)
        .and_then(|p| p.validate().map_err(Into::into))
        .err()
        .ok_or("deux groupes ont réglé `harmony`")?;
    assert!(error.to_string().contains("harmony"), "{error}");
    Ok(())
}

/// Grille de l'utilisateur : training remplace `harmony.parts` par une boucle sans étiquette et
/// garde `[session]` et `[arc]` du profil distribué. Les étiquettes n'y désignent rien : le profil
/// est accepté et la grille de l'utilisateur joue à chaque chorus.
#[test]
fn la_grille_de_l_utilisateur_reste_prioritaire_sur_les_etiquettes() -> TestResult {
    let arc = r#"
[[stages]]
choruses = 4
variants = [{ harmony = [{ tag = "b" }] }]
"#;
    let p = edited(&profile(true, Some(SESSION_A), Some(arc))?, |v| {
        set(
            v,
            &["harmony", "parts", "Blues"],
            parse(&format!("kind = \"chord_loop\"\nloops = [{}]", one_chord(9, "m7", None)))?,
        )
    })?;
    for seed in 1..=4 {
        let flow = stream(&p, seed, CHORUSES * BLUES)?;
        assert_eq!(roots(&flow), vec![9; CHORUSES], "seed {seed}");
    }
    Ok(())
}

#[test]
fn une_etiquette_sans_boucle_dans_la_partie_laisse_le_tirage_de_l_air() -> TestResult {
    // Deux boucles sans étiquette : la partie ignore les étiquettes (il n'y a rien à restreindre)
    // et le flux reste celui du profil sans étiquettes d'harmonie.
    let bare = |session: Option<&str>| -> TestResult<StyleProfile> {
        edited(&profile(true, session, None)?, |v| {
            set(
                v,
                &["harmony", "parts", "Blues"],
                parse(&format!(
                    "kind = \"chord_loop\"\nloops = [{}, {}]",
                    one_chord(0, "7", None),
                    one_chord(7, "m7", None)
                ))?,
            )
        })
    };
    let reference = bare(Some(SESSION_WITHOUT_TAGS))?;
    let with_tags = bare(Some(SESSION_A))?;
    for seed in 1..=8 {
        assert_eq!(
            roots(&stream(&reference, seed, CHORUSES * BLUES)?),
            roots(&stream(&with_tags, seed, CHORUSES * BLUES)?),
            "seed {seed}"
        );
    }
    Ok(())
}
