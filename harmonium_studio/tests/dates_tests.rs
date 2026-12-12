//! Les dates de dernière modification du style et de ses sous-styles : ce que le studio embarque
//! de l'historique git (`build.rs`) et ce que les profils distribués déclarent (`updated`).

use harmonium_core::StyleProfile;
use harmonium_studio::{
    dates::{HISTORY_AVAILABLE, PROFILE_DATES, StampSource, StyleStamp, profile_updated},
    live::{Session, VariantChoice},
    live_screen::variant_entry,
};

#[test]
fn a_stamp_says_where_its_date_comes_from() {
    let history = StyleStamp { date: "2026-12-11".into(), source: StampSource::History };
    assert_eq!(history.label(), "updated 2026-12-11");
    let files = StyleStamp { date: "2026-12-12".into(), source: StampSource::Files };
    assert_eq!(files.label(), "updated 2026-12-12 (files)");
    assert_ne!(history.hover(), files.hover());
}

#[test]
fn a_variant_entry_carries_its_date_when_it_has_one() {
    let dated = VariantChoice { name: "bolero".into(), updated: Some("2026-12-10".into()) };
    assert_eq!(variant_entry(&dated), "bolero · 2026-12-10");
    let undated = VariantChoice { name: "son".into(), updated: None };
    assert_eq!(variant_entry(&undated), "son");
}

/// Sans historique git complet (archive, clone superficiel), la table est vide : le studio ne dit
/// aucune date plutôt qu'une date fausse.
#[test]
fn the_table_is_empty_without_history_and_covers_every_distributed_profile_with_it()
-> Result<(), String> {
    if !HISTORY_AVAILABLE {
        assert!(PROFILE_DATES.is_empty(), "date inventée sans historique");
        assert!(StyleProfile::distributed().iter().all(|p| profile_updated(&p.meta.id).is_none()));
        return Ok(());
    }
    for profile in StyleProfile::distributed() {
        let id = &profile.meta.id;
        let date = profile_updated(id).ok_or(format!("{id} : aucune date dans l'historique"))?;
        assert_eq!(date.len(), 10, "{id} : {date}");
        assert!(date.as_bytes()[4] == b'-' && date.as_bytes()[7] == b'-', "{date}");
    }
    assert_eq!(PROFILE_DATES.len(), StyleProfile::distributed().len(), "un dossier par profil");
    Ok(())
}

/// La date d'un sous-style ne dépasse jamais celle de son profil : le profil change à chaque
/// commit qui touche ses fichiers, `updated` en fait partie.
#[test]
fn no_sub_style_is_dated_after_its_profile() {
    if !HISTORY_AVAILABLE {
        return;
    }
    let mut checked = 0;
    for profile in StyleProfile::distributed() {
        let Some(profile_date) = profile_updated(&profile.meta.id) else { continue };
        for variant in &profile.session.variants {
            let Some(date) = &variant.updated else { continue };
            assert!(
                date.as_str() <= profile_date,
                "{} : « {} » est daté du {date}, après le profil ({profile_date})",
                profile.meta.id,
                variant.name
            );
            checked += 1;
        }
    }
    assert!(checked >= 28, "{checked} variantes datées vérifiées");
}

/// Ce que le studio montre pour un profil distribué est ce que le profil publie.
#[test]
fn the_live_view_lists_the_dates_of_a_distributed_profiles_sub_styles() -> Result<(), String> {
    let (host, _playback) = harmonium::LiveHost::detached(None, None, &[], 44100.0)?;
    let mut session = Session::new(host);
    let profile = StyleProfile::named("gmd_afrocuban").map_err(|e| e.to_string())?;
    session.perform(harmonium_studio::live::Intent::Command(
        harmonium_core::EngineCommand::SetStyleProfile(Box::new(profile.clone())),
    ))?;
    let view = session.view(web_time::Instant::now());
    let entries: Vec<Vec<String>> = view
        .variant_groups
        .iter()
        .map(|group| group.variants.iter().map(variant_entry).collect())
        .collect();
    let published: Vec<Vec<String>> = profile
        .session
        .exposed
        .iter()
        .map(|group| {
            profile
                .session
                .variants
                .iter()
                .filter(|variant| variant.group == *group)
                .map(|variant| {
                    format!("{} · {}", variant.name, variant.updated.clone().unwrap_or_default())
                })
                .collect()
        })
        .collect();
    assert_eq!(entries, published);
    assert!(entries[0].iter().any(|entry| entry == "son · 2026-12-10"), "{entries:?}");
    Ok(())
}
