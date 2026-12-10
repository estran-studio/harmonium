//! Habillage wasm-bindgen de [`Moteur`](crate::Moteur) : une classe `Musique` pour la page.
// Le code généré par `#[wasm_bindgen]` contient du `unsafe`.
#![allow(unsafe_code)]

use wasm_bindgen::prelude::*;

use crate::Moteur;

fn erreur(e: String) -> JsError {
    JsError::new(&e)
}

/// Le moteur d'une page : ses blocs PCM sont programmés par elle sur son `AudioContext`.
#[wasm_bindgen]
pub struct Musique {
    moteur: Moteur,
}

#[wasm_bindgen]
impl Musique {
    /// `banque` : SoundFont principale ; `percussion` : banque de percussion ; `cadence` : Hz de
    /// l'`AudioContext`.
    #[wasm_bindgen(constructor)]
    pub fn new(
        banque: Option<Vec<u8>>,
        percussion: Option<Vec<u8>>,
        cadence: f64,
    ) -> Result<Musique, JsError> {
        Moteur::nouveau(banque.as_deref(), percussion.as_deref(), cadence)
            .map(|moteur| Musique { moteur })
            .map_err(erreur)
    }

    /// Joue le profil `id` depuis sa mesure 1 : le prochain bloc rendu en est le premier temps.
    pub fn theme(
        &mut self,
        id: &str,
        graine: u32,
        secondes_par_pulsation: f64,
        sautees: usize,
        arousal: f32,
        valence: f32,
        densite: f32,
        tension: f32,
    ) -> Result<(), JsError> {
        self.moteur
            .theme(
                id,
                u64::from(graine),
                secondes_par_pulsation,
                sautees,
                [arousal, valence, densite, tension],
            )
            .map_err(erreur)
    }

    pub fn emotions(
        &mut self,
        arousal: f32,
        valence: f32,
        densite: f32,
        tension: f32,
    ) -> Result<(), JsError> {
        self.moteur.emotions([arousal, valence, densite, tension]).map_err(erreur)
    }

    /// Durée d'une pulsation du profil (tempo du jeu), dès la mesure suivante.
    pub fn pulsation(&mut self, secondes: f64) -> Result<(), JsError> {
        self.moteur.pulsation(secondes).map_err(erreur)
    }

    /// `frames` échantillons à la suite des précédents : `frames` de L puis `frames` de R.
    pub fn rendre(&mut self, frames: usize) -> Vec<f32> {
        self.moteur.rendre(frames)
    }

    /// Échantillons rendus depuis le début.
    pub fn rendues(&self) -> f64 {
        self.moteur.rendues() as f64
    }

    /// Fois que le garde-fou a dû replacer le moteur (0 en marche normale).
    pub fn relances(&self) -> u32 {
        self.moteur.relances()
    }

    /// Mesure en cours de lecture (1 pour la première).
    pub fn mesure(&mut self) -> usize {
        self.moteur.position().mesure
    }

    /// Échantillon où commence la pulsation en cours.
    pub fn debut_pulsation(&mut self) -> f64 {
        self.moteur.position().debut_pulsation as f64
    }
}
