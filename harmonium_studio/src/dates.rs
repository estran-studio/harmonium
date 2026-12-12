//! La date de dernière modification du style qui joue, écrite à côté du choix du style.
//!
//! Deux sources, dites à l'écran :
//! - un profil **distribué** : la date du dernier commit qui touche son dossier `profiles/<id>/`
//!   (hors `README.md`), calculée à la compilation du studio (`build.rs`) et embarquée ; sans
//!   historique git exploitable (archive, clone superficiel, build hors dépôt) la table est vide et
//!   le studio n'écrit aucune date ;
//! - un profil **chargé d'un dossier** (lien, `--open`, atelier) : la date de modification la plus
//!   récente de ses fichiers, puisque son historique n'est pas celui du dépôt.
//!
//! Les dates des sous-styles ne passent pas ici : elles sont des données du profil
//! (`SessionVariant::updated`), lues par la vue Live.

use std::time::SystemTime;

use crate::platform::local_date;

include!(concat!(env!("OUT_DIR"), "/profile_dates.rs"));

/// La date du dernier commit qui touche le profil distribué `id` ; `None` : profil absent de la
/// table (pas un profil distribué, ou historique indisponible).
#[must_use]
pub fn profile_updated(id: &str) -> Option<&'static str> {
    PROFILE_DATES.iter().find(|(known, _)| *known == id).map(|(_, date)| *date)
}

/// D'où vient une date de style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampSource {
    /// Dernier commit du dossier du profil dans le dépôt.
    History,
    /// Date de modification la plus récente des fichiers du dossier chargé.
    Files,
}

/// La date de dernière modification d'un style, avec sa source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleStamp {
    /// `AAAA-MM-JJ`.
    pub date: String,
    pub source: StampSource,
}

impl StyleStamp {
    /// Le texte affiché à côté du choix du style : « updated 2026-12-11 », suivi de « (files) »
    /// quand la date est celle des fichiers du dossier chargé.
    #[must_use]
    pub fn label(&self) -> String {
        match self.source {
            StampSource::History => format!("updated {}", self.date),
            StampSource::Files => format!("updated {} (files)", self.date),
        }
    }

    /// L'explication de la source, en infobulle.
    #[must_use]
    pub fn hover(&self) -> &'static str {
        match self.source {
            StampSource::History => {
                "Date of the last commit that touched this style's profile folder (README excluded)."
            }
            StampSource::Files => {
                "Newest modification time of the files loaded from the profile folder (local time)."
            }
        }
    }
}

/// La date du profil distribué `profile_id`, d'après l'historique du dépôt.
#[must_use]
pub fn history_stamp(profile_id: &str) -> Option<StyleStamp> {
    profile_updated(profile_id)
        .map(|date| StyleStamp { date: date.to_owned(), source: StampSource::History })
}

/// La date d'un profil chargé d'un dossier : `modified`, la modification la plus récente de ses
/// fichiers, à l'heure locale.
#[must_use]
pub fn files_stamp(modified: SystemTime) -> StyleStamp {
    StyleStamp { date: local_date(modified), source: StampSource::Files }
}
