//! Pages qui présentent le projet, hors des parcours.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::Settings;
use crate::course::split_header;
use crate::directive::Expander;
use crate::markdown::{self, Heading};

/// Fichiers de `contenu/pages`. Chacun donne une adresse à la racine du site.
const NAMES: [&str; 2] = ["presentation", "auteur"];

pub struct Article {
    pub path: String,
    pub title: String,
    pub summary: String,
    pub html: String,
    pub headings: Vec<Heading>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    titre: String,
    resume: String,
}

pub fn read(root: &Path, settings: &Settings) -> Result<Vec<Article>> {
    let expander = Expander::new(root, settings);
    let articles = NAMES
        .iter()
        .map(|name| article(&expander, name).with_context(|| format!("contenu/pages/{name}.md")));
    articles.collect()
}

fn article(expander: &Expander, name: &str) -> Result<Article> {
    let text = expander.read(&format!("contenu/pages/{name}.md"))?;
    let (header, body) = split_header(&text)?;
    let header: Header = toml::from_str(header)?;
    let rendered = markdown::render(&expander.expand(body)?)?;
    Ok(Article {
        path: format!("/{name}/"),
        title: markdown::typography(&header.titre),
        summary: markdown::typography(&header.resume),
        html: rendered.html,
        headings: rendered.headings,
    })
}
