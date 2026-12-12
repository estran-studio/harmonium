//! Dates de dernière modification des profils distribués, pour l'écran Live.
//!
//! Écrit `$OUT_DIR/profile_dates.rs` : pour chaque dossier `profiles/<id>/`, la date (`AAAA-MM-JJ`,
//! date d'auteur) du dernier commit qui touche autre chose que son `README.md`. Une seule
//! commande git lit l'historique de `profiles/`.
//!
//! Sans historique exploitable (pas de dépôt git, git absent, clone superficiel dont la date serait
//! celle du dernier commit récupéré et non celle du profil), la table est vide et
//! `HISTORY_AVAILABLE` vaut `false` : le studio n'écrit alors aucune date plutôt qu'une date fausse.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

/// La sortie de `git <args>` lancé dans `dir`, si la commande réussit.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).current_dir(dir).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Dernière date d'auteur de chaque profil, d'après `git log --name-only` : les lignes `@<date>`
/// ouvrent un commit, les suivantes sont ses fichiers (chemins depuis la racine du dépôt).
fn history_dates(manifest_dir: &Path) -> Option<BTreeMap<String, String>> {
    if git(manifest_dir, &["rev-parse", "--is-shallow-repository"])?.trim() != "false" {
        return None;
    }
    let log = git(manifest_dir, &["log", "--format=@%as", "--name-only", "--", "../profiles"])?;
    let mut dates: BTreeMap<String, String> = BTreeMap::new();
    let mut date = "";
    for line in log.lines().filter(|line| !line.is_empty()) {
        if let Some(day) = line.strip_prefix('@') {
            date = day;
            continue;
        }
        let Some(rest) = line.strip_prefix("profiles/") else { continue };
        let Some((id, file)) = rest.split_once('/') else { continue };
        // La documentation du profil n'est pas le style.
        if file == "README.md" || date.is_empty() {
            continue;
        }
        let latest = dates.entry(id.to_owned()).or_default();
        if date > latest.as_str() {
            date.clone_into(latest);
        }
    }
    Some(dates)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../profiles");
    // Chaque commit, checkout ou rebase de ce worktree ajoute une ligne à son reflog.
    if let Some(path) = git(&manifest_dir, &["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={}", manifest_dir.join(path.trim()).display());
    }

    let history = history_dates(&manifest_dir);
    let mut source = format!("pub const HISTORY_AVAILABLE: bool = {};\n", history.is_some());
    source.push_str("pub const PROFILE_DATES: &[(&str, &str)] = &[\n");
    for (id, date) in history.iter().flatten() {
        // Les profils supprimés de l'arbre restent dans l'historique : seuls ceux d'aujourd'hui comptent.
        if manifest_dir.join("../profiles").join(id).join("profile.toml").is_file() {
            source.push_str(&format!("    ({id:?}, {date:?}),\n"));
        }
    }
    source.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR")?).join("profile_dates.rs"), source)?;
    Ok(())
}
