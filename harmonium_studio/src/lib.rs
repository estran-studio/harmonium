//! Harmonium Studio : application egui, native et web (même code).
//!
//! - [`manifest`], [`packager`], [`loading`] : ressources (manifeste, générateur, logique du
//!   chargement). Pures : sans eframe, sans navigateur, sans disque pour le chargement.
//! - [`dates`] : la date de dernière modification du style (historique git embarqué, ou fichiers
//!   du dossier chargé).
//! - [`link`] : les liens d'ouverture `harmonium://open?…` (profil, graine, mesure, boucle…).
//! - [`reload`] : rechargement à chaud des fichiers d'un profil. [`control`] (natif) : canal de
//!   commande local et commande `open`.
//! - [`live`] : l'écran Live sans fenêtre (session, intentions → `EngineCommand`, vues tirées de
//!   la sortie publiée).
//! - [`live_screen`] : l'écran Live dessiné par egui.
//! - [`workbench`] : l'atelier de profils sans fenêtre (brouillon, copie d'un profil distribué,
//!   décodage par le moteur, archive, coloration TOML).
//! - [`workbench_screen`] : l'atelier dessiné par egui (onglet « Workbench »).
//! - [`platform`] : tout ce qui diffère entre le bureau et le navigateur (sortie audio, fichiers et
//!   cache, minuteurs, enregistrements, OSC).
//! - `app` : l'application, du chargement à l'écran Live.
//!
//! Le studio ne lit que le contrat publié du moteur (`BeatInfo`, `MeasureSnapshot`,
//! `EngineReport`) et l'API publique de l'hôte, et ne le pilote que par
//! `LiveHost::apply(EngineCommand)` et `LiveHost::pump()`.

pub mod loading;
pub mod manifest;
pub mod packager;

#[cfg(feature = "app")]
mod app;
#[cfg(all(feature = "app", not(target_arch = "wasm32")))]
pub mod control;
#[cfg(feature = "app")]
pub mod dates;
#[cfg(feature = "app")]
pub mod link;
#[cfg(feature = "app")]
pub mod live;
#[cfg(feature = "app")]
pub mod live_screen;
#[cfg(feature = "app")]
pub mod platform;
#[cfg(feature = "app")]
pub mod reload;
#[cfg(feature = "app")]
pub mod workbench;
#[cfg(feature = "app")]
pub mod workbench_screen;

#[cfg(feature = "app")]
pub use platform::run;
