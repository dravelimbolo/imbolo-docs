//! Réglages du site.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

/// Contenu de `site.toml`, complété par la révision d'Imbolo.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Adresse publique, sans barre finale.
    pub adresse: String,
    pub depot: String,
    pub imbolo: String,
    /// Révision d'Imbolo enseignée, lue dans `site/Cargo.toml`.
    #[serde(skip)]
    pub revision: String,
}

impl Settings {
    pub fn read(root: &Path) -> Result<Self> {
        let text = fs::read_to_string(root.join("site.toml")).context("site.toml")?;
        let mut settings: Self = toml::from_str(&text)?;
        ensure!(
            settings.adresse.starts_with("https://") && !settings.adresse.ends_with('/'),
            "adresse : commencer par https:// et finir sans barre"
        );
        settings.revision = revision(root)?;
        Ok(settings)
    }

    /// Chemin placé devant chaque lien : vide avec un domaine à soi.
    #[must_use]
    pub fn base(&self) -> &str {
        let host_and_path = self.adresse.trim_start_matches("https://");
        host_and_path
            .find('/')
            .map_or("", |start| &host_and_path[start..])
    }
}

fn revision(root: &Path) -> Result<String> {
    let text = fs::read_to_string(root.join("site/Cargo.toml"))?;
    let manifest: toml::Table = toml::from_str(&text)?;
    let revision = manifest["dependencies"]["imbolo-runtime"]["rev"].as_str();
    Ok(revision.context("révision d'Imbolo absente")?.to_owned())
}
