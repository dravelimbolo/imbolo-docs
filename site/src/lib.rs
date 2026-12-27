//! Lecture des leçons, rendu des pages et écriture du site.

mod article;
mod course;
mod directive;
pub mod export;
mod highlight;
mod links;
mod markdown;
mod page;
mod search;
pub mod server;
mod settings;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;

pub use course::{Course, Lesson, Stage, Step};
pub use settings::Settings;

/// Fichier publié.
pub struct File {
    pub kind: &'static str,
    pub content: String,
}

/// Site complet, prêt à servir ou à écrire. Les liens y partent de la racine.
pub struct Site {
    pub settings: Settings,
    pub files: BTreeMap<String, File>,
}

/// Dossier du dépôt.
#[must_use]
pub fn root() -> PathBuf {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    own.parent().unwrap_or(own).to_owned()
}

/// Lit le contenu, rend toutes les pages et vérifie leurs liens.
///
/// # Errors
///
/// Renvoie une erreur si une leçon est mal écrite ou si un lien interne ne mène nulle part.
pub fn build(root: &Path) -> Result<Site> {
    let settings = Settings::read(root)?;
    let courses = course::read(root, &settings)?;
    let articles = article::read(root, &settings)?;
    let mut files = page::render(&settings, &courses)?;
    files.extend(page::articles(&settings, &courses, &articles)?);
    files.extend(page::assets(root)?);
    files.insert("/index.json".to_owned(), search::index(&courses)?);
    files.insert("/sitemap.xml".to_owned(), page::sitemap(&settings, &files));
    links::check(&files)?;
    Ok(Site { settings, files })
}
