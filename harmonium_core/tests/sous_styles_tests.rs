//! Phase 021 : sous-styles. Groupes de session exposés à l'hôte (`[session] exposed`), variantes
//! conditionnelles (`when`), clave de session (`clave` de variante), observés dans le flux de
//! `MeasureSnapshot` (`session`, `tempo`) et dans les notes jouées (principe VI).
//!
//! La fixture `grille_sous_styles` (grille 4/4 de `grille_clave`, 16 pas) porte cinq groupes :
//! `sous_style` (bolero, mambo, son), `tempo`, `energie` et `kit` conditionnés par ceux qui les
//! précèdent, `clave`. Les cas de refus réécrivent la section `[session]`.
use std::collections::BTreeSet;

use harmonium_core::{
    StyleProfile, TuningParams,
    compose::TuneGenerator,
    params::MusicalParams,
    report::MeasureSnapshot,
    timeline::{Measure, TrackId},
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const CLAVES: u8 = 75;
const BARS: usize = 48;
const SEEDS: std::ops::RangeInclusive<u64> = 1..=32;

fn load(name: &str) -> TestResult<StyleProfile> {
    Ok(StyleProfile::load(format!(
        "{}/../tests/fixtures/profiles/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))?)
}

fn fixture() -> TestResult<StyleProfile> {
    load("grille_sous_styles")
}

/// Même profil, `[session]` remplacée par `session` (TOML de la section).
fn with_session(p: &StyleProfile, session: &str) -> TestResult<StyleProfile> {
    let mut value: toml::Value = toml::from_str(&p.to_toml()?)?;
    value.as_table_mut().ok_or("profil")?.insert("session".into(), toml::from_str(session)?);
    Ok(StyleProfile::from_toml(&toml::to_string(&value)?)?)
}

fn params(p: &StyleProfile) -> MusicalParams {
    MusicalParams {
        bpm: p.meter.default_bpm,
        time_signature: p.meter.time_signature,
        swing_ratio: p.meter.default_swing_ratio,
        harmony_valence: p.dynamics.neutral_valence,
        intensity: 0.5,
        percussion_density: 1,
        ..Default::default()
    }
}

/// Générateur du profil avec les variantes imposées `(groupe, nom)`.
fn generator(p: &StyleProfile, forced: &[(&str, &str)]) -> TestResult<TuneGenerator> {
    p.validate()?;
    let mut g = TuneGenerator::new(params(p), TuningParams { profile: p.clone() });
    for (group, name) in forced {
        g.force_session_variant_named(group, name)?;
    }
    Ok(g)
}

fn measures(
    p: &StyleProfile,
    forced: &[(&str, &str)],
    seed: u64,
    bars: usize,
) -> TestResult<Vec<Measure>> {
    let mut g = generator(p, forced)?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Ok((1..=bars).map(|bar| g.generate_measure(bar, &mut rng)).collect())
}

fn stream(
    p: &StyleProfile,
    forced: &[(&str, &str)],
    seed: u64,
    bars: usize,
) -> TestResult<Vec<MeasureSnapshot>> {
    Ok(measures(p, forced, seed, bars)?.iter().map(MeasureSnapshot::from_measure).collect())
}

fn drawn(s: &MeasureSnapshot, group: &str) -> String {
    s.session.iter().find(|v| v.group == group).map(|v| v.name.clone()).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Schéma publié
// ---------------------------------------------------------------------------

#[test]
fn les_groupes_exposes_sont_publies_dans_le_profil() -> TestResult {
    let p = fixture()?;
    assert_eq!(p.session.exposed, ["sous_style", "clave"]);
    // Aller-retour TOML : `exposed`, `when` et `clave` survivent.
    let back = StyleProfile::from_toml(&p.to_toml()?)?;
    assert_eq!(back.session, p.session);
    assert!(p.session.variants.iter().any(|v| !v.when.is_empty()));
    assert!(p.session.variants.iter().any(|v| v.clave.is_some()));
    // Un profil sans `exposed` ni `when` ne les sérialise pas : dumps inchangés.
    let plain = load("grille_habillage")?;
    assert!(plain.session.exposed.is_empty());
    let text = plain.to_toml()?;
    assert!(!text.contains("exposed") && !text.contains("when"), "{text}");
    Ok(())
}

// ---------------------------------------------------------------------------
// Tirage conditionnel
// ---------------------------------------------------------------------------

/// Plage de tempo de la variante de tempo `name`.
fn tempo_range(name: &str) -> TestResult<std::ops::RangeInclusive<f32>> {
    Ok(match name {
        "lent" => 70.0..=90.0,
        "vif" => 160.0..=200.0,
        "moyen" => 100.0..=120.0,
        other => return Err(format!("tempo « {other} » inconnu").into()),
    })
}

/// Vérifie les conditions de la fixture sur un snapshot ; renvoie le quadruplet tiré.
fn check_conditions(s: &MeasureSnapshot, context: &str) -> TestResult<[String; 4]> {
    let (style, tempo, energy, kit) =
        (drawn(s, "sous_style"), drawn(s, "tempo"), drawn(s, "energie"), drawn(s, "kit"));
    let allowed_tempos: &[&str] = match style.as_str() {
        "bolero" => &["lent"],
        "mambo" => &["vif", "moyen"],
        "son" => &["moyen"],
        other => return Err(format!("{context} : sous-style « {other} »").into()),
    };
    assert!(allowed_tempos.contains(&tempo.as_str()), "{context} : {style} avec tempo {tempo}");
    assert!(tempo_range(&tempo)?.contains(&s.tempo), "{context} : {tempo} à {} BPM", s.tempo);
    match energy.as_str() {
        "douce" => assert!(
            style != "mambo" && tempo != "vif",
            "{context} : douce hors condition ({style}, {tempo})"
        ),
        "forte" => assert!(style != "bolero", "{context} : forte hors condition ({style})"),
        "normale" => {}
        other => return Err(format!("{context} : énergie « {other} »").into()),
    }
    if kit == "balais" {
        assert_eq!(tempo, "lent", "{context} : balais hors condition");
    }
    assert_eq!(s.session.len(), 5, "{context} : un tirage par groupe, {:?}", s.session);
    Ok([style, tempo, energy, kit])
}

#[test]
fn la_condition_est_respectee_sur_32_graines() -> TestResult {
    let p = fixture()?;
    let mut seen = BTreeSet::new();
    let mut energies = BTreeSet::new();
    for seed in SEEDS {
        let flow = stream(&p, &[], seed, 12)?;
        let [style, tempo, energy, _] = check_conditions(&flow[0], &format!("graine {seed}"))?;
        for s in &flow {
            assert_eq!(s.session, flow[0].session, "graine {seed} : une variante par session");
        }
        seen.insert((style, tempo));
        energies.insert(energy);
    }
    // La condition restreint sans figer : chaque couple permis sort, aucun autre.
    let expected: BTreeSet<(String, String)> =
        [("bolero", "lent"), ("mambo", "vif"), ("mambo", "moyen"), ("son", "moyen")]
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect();
    assert_eq!(seen, expected, "32 graines");
    assert_eq!(energies.len(), 3, "les trois énergies sortent : {energies:?}");
    Ok(())
}

#[test]
fn imposer_un_groupe_expose_fait_se_retirer_les_dependants() -> TestResult {
    let p = fixture()?;
    let mut mambo_energies = BTreeSet::new();
    let mut bolero_kits = BTreeSet::new();
    for seed in SEEDS {
        let flow = stream(&p, &[("sous_style", "bolero")], seed, 4)?;
        let [style, tempo, energy, kit] = check_conditions(&flow[0], &format!("graine {seed}"))?;
        assert_eq!((style.as_str(), tempo.as_str()), ("bolero", "lent"));
        assert_ne!(energy, "forte", "graine {seed}");
        bolero_kits.insert(kit);
        assert!((70.0..=90.0).contains(&flow[0].tempo), "graine {seed} : {} BPM", flow[0].tempo);

        let flow = stream(&p, &[("sous_style", "mambo")], seed, 4)?;
        let [style, tempo, energy, kit] = check_conditions(&flow[0], &format!("graine {seed}"))?;
        assert_eq!(style, "mambo");
        assert!(tempo == "vif" || tempo == "moyen", "graine {seed} : {tempo}");
        assert_ne!(energy, "douce", "graine {seed}");
        assert_eq!(kit, "jazz", "graine {seed} : les balais exigent un tempo lent");
        mambo_energies.insert(energy);
    }
    // Les dépendants se retirent sur leur propre flux : la variété par graine reste.
    assert_eq!(mambo_energies.len(), 2, "{mambo_energies:?}");
    assert_eq!(bolero_kits.len(), 2, "{bolero_kits:?}");
    Ok(())
}

#[test]
fn une_variante_imposee_hors_condition_est_acceptee() -> TestResult {
    let p = fixture()?;
    for seed in SEEDS {
        // « vif » n'est tirable qu'avec un mambo : imposé sous un bolero, il l'emporte.
        let forced = [("sous_style", "bolero"), ("tempo", "vif")];
        let flow = stream(&p, &forced, seed, 4)?;
        let s = &flow[0];
        assert_eq!(drawn(s, "sous_style"), "bolero");
        assert_eq!(drawn(s, "tempo"), "vif", "graine {seed}");
        assert!((160.0..=200.0).contains(&s.tempo), "graine {seed} : {} BPM", s.tempo);
        // Les dépendants se retirent parmi leurs variantes tirables pour (bolero, vif) : ni
        // « douce » (tempo lent ou moyen), ni « forte » (mambo ou son), ni balais.
        assert_eq!(drawn(s, "energie"), "normale", "graine {seed}");
        assert_eq!(drawn(s, "kit"), "jazz", "graine {seed}");
    }
    // Imposer seul un tempo hors condition du sous-style tiré.
    let mut off_condition = 0;
    for seed in SEEDS {
        let flow = stream(&p, &[("tempo", "lent")], seed, 2)?;
        let style = drawn(&flow[0], "sous_style");
        assert_eq!(drawn(&flow[0], "tempo"), "lent");
        assert!((70.0..=90.0).contains(&flow[0].tempo), "graine {seed}");
        off_condition += usize::from(style != "bolero");
    }
    assert!(off_condition > 0, "témoin : « lent » imposé sous un autre sous-style que bolero");
    Ok(())
}

#[test]
fn imposer_ne_deplace_pas_les_groupes_independants() -> TestResult {
    let p = fixture()?;
    for seed in SEEDS {
        let free = stream(&p, &[], seed, 2)?;
        let forced = stream(&p, &[("clave", "deux_trois")], seed, 2)?;
        // Le groupe `clave` ne conditionne rien : le reste du tirage est celui de la graine.
        for group in ["sous_style", "tempo", "energie", "kit"] {
            assert_eq!(drawn(&free[0], group), drawn(&forced[0], group), "graine {seed} {group}");
        }
        assert_eq!(free[0].tempo, forced[0].tempo, "graine {seed}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Clave de session
// ---------------------------------------------------------------------------

/// Côté de la clave d'une mesure d'après les attaques de ses claves : « trois » aux pas 0, 6, 12 ;
/// « deux » aux pas 4, 8 ; `None` hors clave.
fn clave_side(measure: &Measure) -> Option<bool> {
    let steps: Vec<usize> = measure
        .notes_for_track(TrackId::PercussionHigh)
        .iter()
        .filter(|n| n.pitch == CLAVES)
        .map(|n| n.start_step)
        .collect();
    match steps[..] {
        [0, 6, 12] => Some(true),
        [4, 8] => Some(false),
        _ => None,
    }
}

/// Même côté pour le comping : motif « trois » aux pas 0, 6, 12 ; « deux » aux pas 4, 8, 14.
fn comping_side(measure: &Measure) -> Option<bool> {
    let steps: Vec<usize> = measure
        .notes_for_track(TrackId::Chords)
        .iter()
        .map(|n| n.start_step)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    match steps[..] {
        [0, 6, 12] => Some(true),
        [4, 8, 14] => Some(false),
        _ => None,
    }
}

#[test]
fn la_clave_imposee_aligne_comping_et_batterie_quelle_que_soit_la_graine() -> TestResult {
    let p = fixture()?;
    // Mesure 1 (indice 0) : « trois » dans une 3-2, « deux » dans une 2-3 ; le cycle alterne
    // ensuite d'un bout à l'autre de l'air, chorus compris.
    for (name, first_is_three) in [("trois_deux", true), ("deux_trois", false)] {
        for seed in SEEDS {
            let flow = measures(&p, &[("clave", name)], seed, BARS)?;
            for (n, measure) in flow.iter().enumerate() {
                let expected = Some((n % 2 == 0) == first_is_three);
                assert_eq!(clave_side(measure), expected, "{name} graine {seed} mesure {}", n + 1);
                assert_eq!(
                    comping_side(measure),
                    expected,
                    "{name} graine {seed} mesure {}",
                    n + 1
                );
            }
            let snapshot = MeasureSnapshot::from_measure(&flow[0]);
            assert_eq!(drawn(&snapshot, "clave"), name);
        }
    }
    // Témoin : sous `either` (variante « libre » ou profil nu), la graine tire le sens.
    let mut first_sides = BTreeSet::new();
    for seed in SEEDS {
        let flow = measures(&p, &[("clave", "libre")], seed, 4)?;
        first_sides.insert(clave_side(&flow[0]));
    }
    assert_eq!(first_sides.len(), 2, "32 graines : des claves 3-2 et des claves 2-3");
    Ok(())
}

#[test]
fn la_clave_du_profil_reste_celle_d_une_session_sans_variante_de_clave() -> TestResult {
    // Sans groupe `clave`, le sens est celui de `[clave].direction`.
    let p = with_session(&fixture()?, "[[variants]]\ngroup = \"x\"\nname = \"a\"\n")?;
    let mut first_sides = BTreeSet::new();
    for seed in SEEDS {
        first_sides.insert(clave_side(&measures(&p, &[], seed, 2)?[0]));
    }
    assert_eq!(first_sides.len(), 2, "`either` du profil : tiré par air");
    // Une variante de clave fixe le sens sur toutes les graines, `[clave].direction` ignoré.
    let p = with_session(
        &fixture()?,
        "[[variants]]\ngroup = \"x\"\nname = \"a\"\nclave = \"two_three\"\n",
    )?;
    for seed in SEEDS {
        assert_eq!(clave_side(&measures(&p, &[], seed, 2)?[0]), Some(false), "graine {seed}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Seek et rejeu
// ---------------------------------------------------------------------------

#[test]
fn le_tirage_conditionnel_se_rejoue_apres_un_seek() -> TestResult {
    let p = fixture()?;
    let cases: [&[(&str, &str)]; 3] = [
        &[],
        &[("sous_style", "mambo"), ("clave", "deux_trois")],
        &[("sous_style", "bolero"), ("tempo", "vif")],
    ];
    for forced in cases {
        for seed in [1, 2, 7, 19] {
            let first = stream(&p, forced, seed, BARS)?;
            let again = stream(&p, forced, seed, BARS)?;
            assert_eq!(
                serde_json::to_string(&first)?,
                serde_json::to_string(&again)?,
                "{forced:?} graine {seed} : même sortie"
            );
            let mut g = generator(&p, forced)?;
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            for bar in 1..=BARS {
                let _ = g.generate_measure(bar, &mut rng);
            }
            g.reset_to_initial();
            assert!(g.session().is_none(), "le rejeu retire la variante tirée");
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            g.silent_advance(31, &mut rng);
            for bar in 31..=BARS {
                let replayed = MeasureSnapshot::from_measure(&g.generate_measure(bar, &mut rng));
                assert_eq!(
                    serde_json::to_string(&replayed)?,
                    serde_json::to_string(&first[bar - 1])?,
                    "{forced:?} graine {seed}, mesure {bar} après seek"
                );
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Refus au chargement
// ---------------------------------------------------------------------------

fn invalid_on(p: &StyleProfile, session: &str) -> TestResult<String> {
    match with_session(p, session) {
        Ok(_) => Err(format!("accepté : {session}").into()),
        Err(error) => Ok(error.to_string()),
    }
}

fn invalid(session: &str) -> TestResult<String> {
    invalid_on(&fixture()?, session)
}

fn assert_refused(session: &str, field: &str, text: &str) -> TestResult {
    let message = invalid(session)?;
    assert!(message.contains(field) && message.contains(text), "{session:?} : {message}");
    Ok(())
}

#[test]
fn un_when_qui_cite_un_groupe_suivant_ou_inconnu_est_refuse() -> TestResult {
    // Groupe cité après (tirage en un passage : seuls les précédents sont connus).
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nwhen = { b = [\"y\"] }\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\n",
        "session.variants[0].when.b",
        "précéder",
    )?;
    // Son propre groupe.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nwhen = { a = [\"x\"] }\n",
        "session.variants[0].when.a",
        "précéder",
    )?;
    // Groupe inconnu.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nwhen = { zz = [\"x\"] }\n",
        "session.variants[0].when.zz",
        "inconnu",
    )?;
    // Nom inconnu dans le groupe cité.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"p\"\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\nwhen = { a = [\"zzz\"] }\n",
        "session.variants[1].when.a",
        "« zzz »",
    )?;
    // Liste vide : la variante ne serait jamais tirable.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"p\"\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\nwhen = { a = [] }\n",
        "session.variants[1].when.a",
        "au moins un nom",
    )?;
    Ok(())
}

#[test]
fn une_combinaison_sans_variante_tirable_est_refusee() -> TestResult {
    // Le groupe `b` n'a qu'une variante, conditionnée à `a = p` : `a = q` ne laisse rien.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"p\"\n[[variants]]\ngroup = \"a\"\nname = \"q\"\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\nwhen = { a = [\"p\"] }\n",
        "session.variants[2].when",
        "aucune variante tirable du groupe « b » quand a = q",
    )?;
    // Deux groupes cités : (a = q, c = s) n'a pas de variante.
    assert_refused(
        "[[variants]]\ngroup = \"a\"\nname = \"p\"\n[[variants]]\ngroup = \"a\"\nname = \"q\"\n\
         [[variants]]\ngroup = \"c\"\nname = \"r\"\n[[variants]]\ngroup = \"c\"\nname = \"s\"\n\
         [[variants]]\ngroup = \"d\"\nname = \"u\"\nwhen = { a = [\"p\"] }\n\
         [[variants]]\ngroup = \"d\"\nname = \"v\"\nwhen = { c = [\"r\"] }\n",
        "session.variants[4].when",
        "aucune variante tirable du groupe « d »",
    )?;
    // Une variante sans condition couvre tout : accepté.
    with_session(
        &fixture()?,
        "[[variants]]\ngroup = \"a\"\nname = \"p\"\n[[variants]]\ngroup = \"a\"\nname = \"q\"\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\nwhen = { a = [\"p\"] }\n\
         [[variants]]\ngroup = \"b\"\nname = \"z\"\n",
    )?;
    Ok(())
}

#[test]
fn le_produit_des_groupes_cites_est_borne() -> TestResult {
    // Trois groupes de 11 variantes : 1 331 combinaisons, au-delà de 1 024.
    let mut session = String::new();
    for group in ["g0", "g1", "g2"] {
        for v in 0..11 {
            session.push_str(&format!("[[variants]]\ngroup = \"{group}\"\nname = \"n{v}\"\n"));
        }
    }
    session.push_str(
        "[[variants]]\ngroup = \"h\"\nname = \"w\"\n\
         when = { g0 = [\"n0\"], g1 = [\"n0\"], g2 = [\"n0\"] }\n\
         [[variants]]\ngroup = \"h\"\nname = \"libre\"\n",
    );
    assert_refused(&session, "session.variants[33].when", "trop de combinaisons")?;
    // Deux groupes cités : 121 combinaisons, accepté.
    let two = session.replace(", g2 = [\"n0\"]", "");
    with_session(&fixture()?, &two)?;
    Ok(())
}

#[test]
fn un_exposed_invalide_est_refuse_avec_son_chemin() -> TestResult {
    let named = "[[variants]]\ngroup = \"a\"\nname = \"x\"\n";
    // Groupe inconnu, sur le bon indice.
    assert_refused(
        &format!("exposed = [\"a\", \"absent\"]\n{named}"),
        "session.exposed[1]",
        "inconnu",
    )?;
    // Doublon.
    assert_refused(
        &format!("exposed = [\"a\", \"a\"]\n{named}"),
        "session.exposed[1]",
        "déjà exposé",
    )?;
    // Variante sans nom dans un groupe exposé.
    assert_refused(
        "exposed = [\"a\"]\n[[variants]]\ngroup = \"a\"\nname = \"x\"\n\
         [[variants]]\ngroup = \"a\"\n",
        "session.variants[1].name",
        "exposé",
    )?;
    // Nom dupliqué dans un groupe exposé.
    assert_refused(
        "exposed = [\"a\"]\n[[variants]]\ngroup = \"a\"\nname = \"x\"\n\
         [[variants]]\ngroup = \"a\"\nname = \"x\"\n",
        "session.variants[1].name",
        "déjà pris",
    )?;
    // Hors d'un groupe exposé, les noms vides ou dupliqués restent permis.
    with_session(
        &fixture()?,
        "[[variants]]\ngroup = \"a\"\n[[variants]]\ngroup = \"a\"\nname = \"x\"\n\
         [[variants]]\ngroup = \"a\"\nname = \"x\"\n",
    )?;
    // `exposed` sans variantes : le groupe n'existe pas.
    assert_refused("exposed = [\"a\"]\n", "session.exposed[0]", "inconnu")?;
    Ok(())
}

#[test]
fn une_clave_de_variante_exige_la_section_clave_et_un_seul_groupe() -> TestResult {
    // Profil sans `[clave]`.
    let message = invalid_on(
        &load("grille_habillage")?,
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nclave = \"either\"\n",
    )?;
    assert!(
        message.contains("session.variants[0].clave") && message.contains("[clave]"),
        "{message}"
    );
    // Deux groupes qui règlent la clave.
    let message = invalid(
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nclave = \"three_two\"\n\
         [[variants]]\ngroup = \"b\"\nname = \"y\"\nclave = \"two_three\"\n",
    )?;
    assert!(
        message.contains("session.variants[1].clave") && message.contains("« a »"),
        "{message}"
    );
    // Valeur inconnue.
    let message = invalid("[[variants]]\ngroup = \"a\"\nclave = \"cinq_deux\"\n")?;
    assert!(message.contains("cinq_deux") || message.contains("clave"), "{message}");
    // Plusieurs variantes d'un même groupe : permis.
    with_session(
        &fixture()?,
        "[[variants]]\ngroup = \"a\"\nname = \"x\"\nclave = \"three_two\"\n\
         [[variants]]\ngroup = \"a\"\nname = \"y\"\nclave = \"two_three\"\n",
    )?;
    Ok(())
}

#[test]
fn les_noms_inconnus_de_l_imposition_sont_refuses() -> TestResult {
    let p = fixture()?;
    let mut g = generator(&p, &[])?;
    assert!(g.force_session_variant_named("sous_style", "songo").is_err());
    assert!(g.force_session_variant_named("absent", "son").is_err());
    // Un groupe conditionnel s'impose par son nom, quelle que soit sa condition.
    g.force_session_variant_named("tempo", "vif")?;
    assert_eq!(g.forced_session_variants().len(), 1);
    Ok(())
}

// ---------------------------------------------------------------------------
// Changement à chaud (E19) et `when`
// ---------------------------------------------------------------------------

/// Blues de douze mesures de `grille_habillage` : la frontière de chorus qui suit la mesure 11.
const HOT_BOUNDARY: usize = 13;
const HOT_BARS: usize = 30;

/// `grille_habillage` (arc de profil) habillée de deux groupes : `feel` (calme, vif), dont dépend
/// `kit` (balais seulement calme, power seulement vif, jazz les deux).
fn feel_profile() -> TestResult<StyleProfile> {
    with_session(
        &load("grille_habillage")?,
        "exposed = [\"feel\"]\n\
         [[variants]]\ngroup = \"feel\"\nname = \"calme\"\n\
         [[variants]]\ngroup = \"feel\"\nname = \"vif\"\n\
         [[variants]]\ngroup = \"kit\"\nname = \"balais\"\nwhen = { feel = [\"calme\"] }\n\
         instruments = { percussion_program = 40 }\n\
         [[variants]]\ngroup = \"kit\"\nname = \"jazz\"\nwhen = { feel = [\"calme\", \"vif\"] }\n\
         instruments = { percussion_program = 32 }\n\
         [[variants]]\ngroup = \"kit\"\nname = \"power\"\nwhen = { feel = [\"vif\"] }\n\
         instruments = { percussion_program = 16 }\n",
    )
}

fn compose_bars(
    g: &mut TuneGenerator,
    rng: &mut ChaCha8Rng,
    bars: std::ops::RangeInclusive<usize>,
) -> Vec<MeasureSnapshot> {
    bars.map(|bar| MeasureSnapshot::from_measure(&g.generate_measure(bar, rng))).collect()
}

/// Séance `seed` jusqu'à la mesure 14, puis le changement `apply` demandé depuis la mesure 11 ;
/// renvoie la frontière et le flux recomposé jusqu'à `HOT_BARS`, comme l'hôte le fait.
fn hot_swap(
    p: &StyleProfile,
    forced: &[(&str, &str)],
    seed: u64,
    apply: impl FnOnce(&mut TuneGenerator) -> Result<usize, String>,
) -> TestResult<(usize, Vec<MeasureSnapshot>, Vec<MeasureSnapshot>)> {
    let mut g = generator(p, forced)?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let linear = compose_bars(
        &mut generator(p, forced)?,
        &mut ChaCha8Rng::seed_from_u64(seed),
        1..=HOT_BARS,
    );
    let mut heard = compose_bars(&mut g, &mut rng, 1..=14);
    let boundary = apply(&mut g)?;
    heard.truncate(boundary - 1);
    heard.extend(compose_bars(&mut g, &mut rng, boundary..=HOT_BARS));
    Ok((boundary, heard, linear))
}

/// Le kit `kit` est permis par le `feel` donné.
fn kit_fits(feel: &str, kit: &str) -> bool {
    match kit {
        "balais" => feel == "calme",
        "power" => feel == "vif",
        _ => true,
    }
}

#[test]
fn un_changement_a_chaud_retire_les_groupes_qui_dependent_du_groupe_change() -> TestResult {
    let p = feel_profile()?;
    let mut removed = 0;
    for seed in SEEDS {
        let first = stream(&p, &[], seed, 1)?;
        let (before, kit) = (drawn(&first[0], "feel"), drawn(&first[0], "kit"));
        let target = if before == "calme" { "vif" } else { "calme" };
        let (boundary, heard, linear) =
            hot_swap(&p, &[], seed, |g| g.force_session_variant_named_at("feel", target, 11))?;
        assert_eq!(boundary, HOT_BOUNDARY);
        for (changed, original) in heard.iter().zip(&linear) {
            let bar = changed.index;
            if bar < boundary {
                assert_eq!(drawn(changed, "feel"), before, "graine {seed}, mesure {bar}");
                assert_eq!(drawn(changed, "kit"), drawn(original, "kit"), "mesure {bar}");
            } else {
                assert_eq!(drawn(changed, "feel"), target, "graine {seed}, mesure {bar}");
                let after = drawn(changed, "kit");
                assert!(
                    kit_fits(target, &after),
                    "graine {seed}, mesure {bar} : {after} / {target}"
                );
                removed += usize::from(after != kit);
            }
        }
    }
    assert!(removed > 0, "au moins un kit hors condition a été retiré");
    Ok(())
}

#[test]
fn un_changement_a_chaud_rend_le_tirage_d_un_rejeu_depuis_la_mesure_1() -> TestResult {
    // Même modèle que `ForceSessionVariantNamed` : le groupe dépendant retiré est celui que la
    // graine donne avec la variante imposée.
    let p = feel_profile()?;
    for seed in SEEDS {
        let first = stream(&p, &[], seed, 1)?;
        let target = if drawn(&first[0], "feel") == "calme" { "vif" } else { "calme" };
        let (boundary, heard, _) =
            hot_swap(&p, &[], seed, |g| g.force_session_variant_named_at("feel", target, 11))?;
        let replay = stream(&p, &[("feel", target)], seed, HOT_BARS)?;
        assert_eq!(
            drawn(&heard[boundary - 1], "kit"),
            drawn(&replay[boundary - 1], "kit"),
            "graine {seed}"
        );
    }
    Ok(())
}

#[test]
fn un_groupe_deja_impose_garde_sa_variante_quand_le_groupe_cite_change() -> TestResult {
    let p = feel_profile()?;
    let seed = SEEDS
        .into_iter()
        .find(|&seed| {
            stream(&p, &[], seed, 1).is_ok_and(|first| drawn(&first[0], "feel") == "calme")
        })
        .ok_or("une graine au feel calme")?;
    // `balais` est imposé (hors condition une fois le feel vif) : il l'emporte.
    let (boundary, heard, _) = hot_swap(&p, &[("kit", "balais")], seed, |g| {
        g.force_session_variant_named_at("feel", "vif", 11)
    })?;
    for changed in &heard {
        assert_eq!(drawn(changed, "kit"), "balais", "mesure {}", changed.index);
        assert_eq!(drawn(changed, "feel"), if changed.index < boundary { "calme" } else { "vif" });
    }
    Ok(())
}

#[test]
fn un_groupe_dont_depend_un_groupe_lie_au_tempo_ne_se_change_pas_a_chaud() -> TestResult {
    // `sous_style` conditionne `tempo` : le retirer déplacerait le tempo.
    let p = fixture()?;
    let mut g = generator(&p, &[])?;
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    compose_bars(&mut g, &mut rng, 1..=3);
    let error = g.force_session_variant_named_at("sous_style", "bolero", 2).err().ok_or("refus")?;
    assert!(error.contains("sous_style") && error.contains("tempo"), "{error}");
    assert!(g.forced_session_variants().is_empty(), "rien n'est imposé après un refus");
    // `clave`, `energie` et `kit` ne conditionnent aucun groupe lié au temps : ils se changent.
    g.force_session_variant_named_at("clave", "trois_deux", 2)?;
    g.force_session_variant_named_at("energie", "normale", 2)?;
    Ok(())
}

#[test]
fn un_nouveau_tirage_ne_retire_que_des_variantes_permises_et_garde_ce_qui_regle_le_temps()
-> TestResult {
    let p = fixture()?;
    // Conditions de la fixture : énergie « douce » avec un sous-style bolero/son et un tempo
    // lent/moyen, « forte » avec mambo/son ; kit « balais » avec un tempo lent.
    let fits = |sous_style: &str, tempo: &str, energie: &str, kit: &str| {
        let energie = match energie {
            "douce" => {
                ["bolero", "son"].contains(&sous_style) && ["lent", "moyen"].contains(&tempo)
            }
            "forte" => ["mambo", "son"].contains(&sous_style),
            _ => true,
        };
        energie && (kit != "balais" || tempo == "lent")
    };
    let mut changed = 0;
    for seed in SEEDS {
        let (boundary, heard, linear) =
            hot_swap(&p, &[], seed, |g| g.redraw_session_variants_at(&[], 11))?;
        for (now, original) in heard.iter().zip(&linear).filter(|(s, _)| s.index >= boundary) {
            for pinned in ["sous_style", "tempo"] {
                assert_eq!(drawn(now, pinned), drawn(original, pinned), "graine {seed} : {pinned}");
            }
            let [sous_style, tempo] = ["sous_style", "tempo"].map(|g| drawn(now, g));
            assert!(
                fits(&sous_style, &tempo, &drawn(now, "energie"), &drawn(now, "kit")),
                "graine {seed}, mesure {} : {sous_style} {tempo} {} {}",
                now.index,
                drawn(now, "energie"),
                drawn(now, "kit")
            );
            changed += usize::from(drawn(now, "energie") != drawn(original, "energie"));
        }
    }
    assert!(changed > 0, "l'énergie est retirée quand une autre variante est permise");
    Ok(())
}

// ---------------------------------------------------------------------------
// Date de dernière modification d'une variante (`updated`)
// ---------------------------------------------------------------------------

/// Même profil, chaque variante de session portant `updated = date`.
fn dated(p: &StyleProfile, date: &str) -> TestResult<StyleProfile> {
    let mut value: toml::Value = toml::from_str(&p.to_toml()?)?;
    let variants = value
        .get_mut("session")
        .and_then(|session| session.get_mut("variants"))
        .and_then(toml::Value::as_array_mut)
        .ok_or("session.variants")?;
    for variant in variants {
        variant.as_table_mut().ok_or("variante")?.insert("updated".into(), date.into());
    }
    Ok(StyleProfile::from_toml(&toml::to_string(&value)?)?)
}

#[test]
fn la_date_d_une_variante_est_publiee_sans_agir_sur_la_musique() -> TestResult {
    let plain = fixture()?;
    assert!(plain.session.variants.iter().all(|variant| variant.updated.is_none()));
    assert!(!plain.to_toml()?.contains("updated"), "sans date, rien n'est sérialisé");
    let stamped = dated(&plain, "2026-12-10")?;
    assert!(
        stamped
            .session
            .variants
            .iter()
            .all(|variant| variant.updated.as_deref() == Some("2026-12-10"))
    );
    // Aller-retour TOML.
    assert_eq!(StyleProfile::from_toml(&stamped.to_toml()?)?.session, stamped.session);
    // Mêmes snapshots, mêmes notes : la date n'est pas une donnée musicale.
    for seed in [1, 2, 7] {
        let before = serde_json::to_string(&stream(&plain, &[], seed, BARS)?)?;
        let after = serde_json::to_string(&stream(&stamped, &[], seed, BARS)?)?;
        assert_eq!(before, after, "graine {seed}");
    }
    Ok(())
}

#[test]
fn une_date_de_variante_invalide_est_refusee_avec_son_chemin() -> TestResult {
    let with =
        |date: &str| format!("[[variants]]\ngroup = \"a\"\nname = \"x\"\nupdated = \"{date}\"\n");
    for bad in [
        "",
        "2026-12-1",
        "26-12-10",
        "2026/12/10",
        "2026-13-01",
        "2026-00-10",
        "2026-12-32",
        "2026-02-29",
        "2026-04-31",
        "2026-12-1a",
        "+026-12-10",
    ] {
        assert_refused(&with(bad), "session.variants[0].updated", "AAAA-MM-JJ")?;
    }
    for good in ["2026-12-10", "2024-02-29", "2000-02-29", "2026-01-31"] {
        with_session(&fixture()?, &with(good))?;
    }
    // 1900 n'est pas bissextile, 2000 l'est.
    assert_refused(&with("1900-02-29"), "session.variants[0].updated", "AAAA-MM-JJ")?;
    Ok(())
}

#[test]
fn tout_groupe_expose_d_un_profil_distribue_date_chacune_de_ses_variantes() {
    let mut checked = 0;
    for profile in StyleProfile::distributed() {
        for group in &profile.session.exposed {
            for variant in profile.session.variants.iter().filter(|v| v.group == *group) {
                assert!(
                    variant.updated.is_some(),
                    "{} : la variante « {} » du groupe exposé « {group} » n'a pas de `updated`",
                    profile.meta.id,
                    variant.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "aucun groupe exposé parmi les profils distribués");
}
