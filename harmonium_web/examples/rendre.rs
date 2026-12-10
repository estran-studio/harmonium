//! Rend un thème hors ligne en WAV (la preuve d'écoute du jeu) avec le même `Moteur` que la page.
//!
//! `cargo run --release -p harmonium_web --example rendre -- <profil> <secondes> <temps_par_pulsation>
//!  <temps_par_minute> <banque.sf2> <sortie.wav> [arousal valence densité tension]...`
//! Les groupes d'émotions successifs se partagent la durée à parts égales (un passage de l'un à
//! l'autre, à la mesure de jeu).

use harmonium_web::Moteur;

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 6 {
        return Err(
            "profil secondes temps_par_pulsation temps_par_minute banque.sf2 sortie.wav [emotions]"
                .into(),
        );
    }
    let nombre = |i: usize| a[i].parse::<f64>().map_err(|e| e.to_string());
    let (secondes, tpp, tpm) = (nombre(1)?, nombre(2)?, nombre(3)?);
    let banque = std::fs::read(&a[4]).map_err(|e| e.to_string())?;
    let mut groupes: Vec<[f32; 4]> = a[6..]
        .chunks(4)
        .map(|c| {
            let mut e = [0.0f32; 4];
            for (i, v) in c.iter().enumerate() {
                e[i] = v.parse().unwrap_or(0.5);
            }
            e
        })
        .collect();
    if groupes.is_empty() {
        groupes.push([0.5, 0.3, 0.5, 0.2]);
    }
    let cadence = 48_000.0;
    let mut m = Moteur::nouveau(Some(&banque), None, cadence)?;
    let temps = 60.0 / tpm;
    m.theme(&a[0], 1, temps * tpp, 0, groupes[0])?;
    let total = (secondes * cadence) as usize;
    let bloc = 4800;
    let mut spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    spec.channels = 2;
    let mut w = hound::WavWriter::create(&a[5], spec).map_err(|e| e.to_string())?;
    let mut fait = 0;
    let mut groupe = 0;
    while fait < total {
        let g = ((fait as f64 / total as f64) * groupes.len() as f64) as usize;
        if g != groupe {
            groupe = g;
            m.emotions(groupes[g])?;
        }
        let n = bloc.min(total - fait);
        let p = m.rendre(n);
        for i in 0..n {
            for c in 0..2 {
                w.write_sample((p[c * n + i].clamp(-1.0, 1.0) * 32767.0) as i16)
                    .map_err(|e| e.to_string())?;
            }
        }
        fait += n;
    }
    w.finalize().map_err(|e| e.to_string())
}
