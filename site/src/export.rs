//! Écriture des fichiers pour un hébergement statique.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::{Site, links};

/// Écrit le site dans un dossier neuf ou vide et rend le nombre de fichiers.
///
/// # Errors
///
/// Renvoie une erreur si le dossier contient déjà quelque chose ou ne peut pas être écrit.
pub fn write(site: &Site, directory: &Path) -> Result<usize> {
    fs::create_dir_all(directory)?;
    let is_empty = fs::read_dir(directory)?.next().is_none();
    ensure!(is_empty, "{} n'est pas vide", directory.display());
    let base = site.settings.base();
    for (path, file) in &site.files {
        let target = directory.join(name(path));
        let parent = target.parent().unwrap_or(directory);
        fs::create_dir_all(parent)?;
        let content = if file.kind.starts_with("text/html") {
            links::rebase(&file.content, base)
        } else {
            file.content.clone()
        };
        fs::write(&target, content).with_context(|| target.display().to_string())?;
    }
    Ok(site.files.len())
}

/// `/rust/` devient `rust/index.html`.
fn name(path: &str) -> String {
    let relative = path.trim_start_matches('/');
    if relative.is_empty() || relative.ends_with('/') {
        format!("{relative}index.html")
    } else {
        relative.to_owned()
    }
}
