//! Les enregistrements hors ligne de la musique du prologue de 1837, avec le même `Moteur` que la page
//! (tempo du jeu, thèmes changés à la mesure de jeu, émotions de `tools/site/musique.js`).
//!
//! `cargo run --release -p harmonium_web --example prologue -- <banque.sf2> <percussion.sf2> <dossier> [temps_par_minute]`
//! Écrit, par thème, `<thème>_calme.wav` et `<thème>_haut.wav`, puis `passage.wav` : le dehors qui monte, la
//! loge, la salle vidée, le chef, le calme.

use harmonium_web::Moteur;

const CADENCE: f64 = 48_000.0;

struct Theme {
    id: &'static str,
    profil: &'static str,
    par_pulsation: f64,
    valence: f32,
    gain: f32,
    sautees: usize,
}

const THEMES: [Theme; 3] = [
    Theme {
        id: "dehors",
        profil: "reel_quebecois",
        par_pulsation: 1.0,
        valence: -0.35,
        gain: 1.25,
        sautees: 2,
    },
    Theme {
        id: "loge",
        profil: "gigue_quebecoise",
        par_pulsation: 1.0,
        valence: 0.3,
        gain: 1.3,
        sautees: 2,
    },
    Theme {
        id: "chef",
        profil: "marche_britannique_coloniale",
        par_pulsation: 2.0,
        valence: -0.6,
        gain: 0.4,
        sautees: 1,
    },
];

/// `emotionsDe` de musique.js : danger, combo, vie → arousal, valence, densité, tension.
fn emotions(danger: f32, combo: f32, vie: f32, valence: f32) -> [f32; 4] {
    let c = (combo / 16.0).min(1.0);
    let d = danger.min(1.0);
    let bas = 1.0 - vie.clamp(0.0, 1.0);
    let pas = |v: f32, bas: f32| ((v.clamp(bas, 1.0)) * 20.0).round() / 20.0;
    [
        pas(0.3 + 0.45 * d + 0.25 * c, 0.0),
        pas(valence, -1.0),
        pas(0.2 + 0.5 * d + 0.3 * c, 0.0),
        pas(0.1 + 0.4 * d + 0.5 * bas * (0.4 + 0.6 * d), 0.0),
    ]
}

struct Sortie {
    fichier: hound::WavWriter<std::io::BufWriter<std::fs::File>>,
}

impl Sortie {
    fn creer(chemin: &str) -> Result<Self, String> {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: CADENCE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        Ok(Self { fichier: hound::WavWriter::create(chemin, spec).map_err(|e| e.to_string())? })
    }
    fn ecrire(&mut self, p: &[f32], n: usize, gain: f32) -> Result<(), String> {
        for i in 0..n {
            for c in 0..2 {
                self.fichier
                    .write_sample(((p[c * n + i] * gain).clamp(-1.0, 1.0) * 32767.0) as i16)
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

/// Rend jusqu'à l'échantillon `fin` (absolu) par blocs de 2 400, comme le fait la page.
fn rendre_jusqua(
    m: &mut Moteur,
    s: &mut u64,
    fin: u64,
    sortie: &mut Sortie,
    gain: f32,
) -> Result<(), String> {
    while *s < fin {
        let n = (fin - *s).min(2400) as usize;
        let p = m.rendre(n);
        sortie.ecrire(&p, n, gain)?;
        *s += n as u64;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 3 {
        return Err("banque.sf2 percussion.sf2 dossier [temps_par_minute]".into());
    }
    let banque = std::fs::read(&a[0]).map_err(|e| e.to_string())?;
    let perc = std::fs::read(&a[1]).map_err(|e| e.to_string())?;
    let tpm: f64 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(129.0);
    let temps = 60.0 / tpm;
    let mesure = |k: u64| (k as f64 * 4.0 * temps * CADENCE).round() as u64;
    std::fs::create_dir_all(&a[2]).map_err(|e| e.to_string())?;

    for th in &THEMES {
        for (nom, danger, combo, vie, mesures) in
            [("calme", 0.0, 0.0, 1.0, 12u64), ("haut", 1.0, 16.0, 0.3, 12)]
        {
            let mut m = Moteur::nouveau(Some(&banque), Some(&perc), CADENCE)?;
            m.theme(
                th.profil,
                1,
                th.par_pulsation * temps,
                th.sautees,
                emotions(danger, combo, vie, th.valence),
            )?;
            let mut sortie = Sortie::creer(&format!("{}/{}_{}.wav", a[2], th.id, nom))?;
            let mut s = 0;
            rendre_jusqua(&mut m, &mut s, mesure(mesures), &mut sortie, th.gain)?;
            sortie.fichier.finalize().map_err(|e| e.to_string())?;
            eprintln!("{} {} : {} mesures, {} relances", th.id, nom, mesures, m.relances());
        }
    }

    // Le passage : (mesure de début, thème, danger, combo, vie)
    let plan: [(u64, usize, f32, f32, f32); 9] = [
        (0, 0, 0.0, 0.0, 1.0),   // dehors, calme
        (4, 0, 0.5, 4.0, 1.0),   // des ennemis s'éveillent
        (6, 0, 1.0, 12.0, 0.6),  // le plein
        (9, 1, 1.0, 16.0, 0.4),  // on entre dans la loge, en plein combat
        (13, 1, 0.0, 0.0, 1.0),  // la salle est vidée
        (16, 1, 0.5, 6.0, 1.0),  // une autre salle
        (19, 2, 1.0, 16.0, 0.3), // le chef
        (25, 2, 0.0, 0.0, 1.0),  // le chef est tombé
        (28, 2, 0.0, 0.0, 1.0),  // fin
    ];
    let mut m = Moteur::nouveau(Some(&banque), Some(&perc), CADENCE)?;
    let mut sortie = Sortie::creer(&format!("{}/passage.wav", a[2]))?;
    let mut s = 0;
    let mut theme = usize::MAX;
    for w in plan.windows(2) {
        let (debut, t, danger, combo, vie) = w[0];
        let th = &THEMES[t];
        let e = emotions(danger, combo, vie, th.valence);
        if t != theme {
            m.theme(th.profil, 1, th.par_pulsation * temps, th.sautees, e)?;
            theme = t;
        } else {
            m.emotions(e)?;
        }
        eprintln!("mesure {debut} : {} {e:?}", th.id);
        rendre_jusqua(&mut m, &mut s, mesure(w[1].0), &mut sortie, th.gain)?;
    }
    sortie.fichier.finalize().map_err(|e| e.to_string())?;
    eprintln!("passage : {} relances", m.relances());
    Ok(())
}
