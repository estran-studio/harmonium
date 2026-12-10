//! Le moteur rendu bloc par bloc tient le temps du jeu : le premier bloc après `theme` est la
//! pulsation 1 de la mesure 1, et chaque pulsation commence à `n × période` à une frame près,
//! sur cinq minutes, sans dérive, malgré le changement de blocs et d'émotions en route (changer
//! d'émotions au dernier pas d'une mesure figeait le moteur avant que `Moteur` les diffère).

use harmonium_web::Moteur;

const CADENCE: f64 = 48_000.0;

fn banque() -> Option<Vec<u8>> {
    let chemin = std::env::var("BANQUE")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/test.sf2").into());
    std::fs::read(chemin).ok()
}

fn verifier(profil: &str, temps_par_pulsation: f64, sautees: usize) -> Result<(), String> {
    let temps = 60.0 / 129.0;
    let periode = temps * temps_par_pulsation * CADENCE;
    let mut m = Moteur::nouveau(banque().as_deref(), None, CADENCE)?;
    m.theme(profil, 1, temps * temps_par_pulsation, sautees, [0.5, 0.3, 0.5, 0.2])?;
    let mut debuts: Vec<u64> = Vec::new();
    let mut bloc = 0;
    while m.rendues() < (300.0 * CADENCE) as u64 {
        // Des blocs de tailles variées, comme les images d'un jeu.
        let n = [480, 733, 1024, 2400, 317][bloc % 5];
        bloc += 1;
        m.rendre(n);
        if bloc % 40 == 0 {
            m.emotions([0.5 + 0.4 * ((bloc / 40) % 2) as f32, 0.3, 0.8, 0.5])?;
        }
        let p = m.position();
        if debuts.last() != Some(&p.debut_pulsation) {
            debuts.push(p.debut_pulsation);
        }
    }
    let attendues = (300.0 * CADENCE / periode) as usize;
    assert!(
        debuts.len() + 2 >= attendues,
        "{profil} : le moteur s'est figé après {} pulsations sur {attendues}",
        debuts.len()
    );
    assert_eq!(m.relances(), 0, "{profil} : le garde-fou a dû replacer le moteur");
    assert_eq!(
        debuts[0], 0,
        "{profil} : la pulsation 1 de la mesure 1 commence au premier échantillon"
    );
    let mut pire: f64 = 0.0;
    for (n, d) in debuts.iter().enumerate() {
        pire = pire.max((*d as f64 - n as f64 * periode).abs());
    }
    // Une frame d'arrondi par pulsation au plus, sans accumulation : l'écart reste sous 2 frames.
    assert!(
        pire < 2.0,
        "{profil} : écart maximal {pire:.2} frames ({:.3} ms)",
        pire / CADENCE * 1000.0
    );
    eprintln!(
        "{profil}: {} pulsations, écart maximal {:.3} ms",
        debuts.len(),
        pire / CADENCE * 1000.0
    );
    Ok(())
}

#[test]
fn gigue_tient_le_temps() -> Result<(), String> {
    verifier("gigue_quebecoise", 1.0, 2)
}

#[test]
fn reel_tient_le_temps() -> Result<(), String> {
    verifier("reel_quebecois", 1.0, 2)
}

#[test]
fn marche_tient_le_temps() -> Result<(), String> {
    verifier("marche_britannique_coloniale", 2.0, 1)
}
