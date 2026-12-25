//! Liens internes : vérification, puis adaptation à l'adresse du site.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::File;

const ATTRIBUTES: [&str; 5] = ["href", "src", "srcset", "action", "data-base"];

/// Refuse une adresse interne qui ne mène à aucun fichier ni à aucune ancre.
pub fn check(files: &BTreeMap<String, File>) -> Result<()> {
    let mut broken = BTreeSet::new();
    for (path, file) in pages(files) {
        for target in tags(&file.content).flat_map(targets) {
            if !leads_somewhere(files, path, target) {
                broken.insert(format!("{path} : {target}"));
            }
        }
    }
    for (path, file) in files.iter().filter(|(path, _)| path.ends_with(".css")) {
        for target in style_targets(&file.content) {
            if !files.contains_key(&target) {
                broken.insert(format!("{path} : {target}"));
            }
        }
    }
    if broken.is_empty() {
        return Ok(());
    }
    let list: Vec<_> = broken.into_iter().collect();
    bail!("liens sans destination :\n{}", list.join("\n"))
}

fn pages(files: &BTreeMap<String, File>) -> impl Iterator<Item = (&String, &File)> {
    files
        .iter()
        .filter(|(_, file)| file.kind.starts_with("text/html"))
}

fn leads_somewhere(files: &BTreeMap<String, File>, page: &str, target: &str) -> bool {
    let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
    let path = if path.is_empty() { page } else { path };
    let Some(file) = files.get(path) else {
        return false;
    };
    anchor.is_empty() || file.content.contains(&format!("id=\"{anchor}\""))
}

/// Fichiers demandés par une feuille de style, tous écrits `url("../dossier/fichier")`.
fn style_targets(css: &str) -> impl Iterator<Item = String> {
    css.split("url(\"").skip(1).map(|part| {
        let target = part.split('"').next().unwrap_or_default();
        format!("/{}", target.trim_start_matches("../"))
    })
}

/// Contenu des balises, sans le texte qui les entoure.
fn tags(html: &str) -> impl Iterator<Item = &str> {
    html.split('<')
        .skip(1)
        .filter_map(|part| Some(part.split_once('>')?.0))
}

fn targets(tag: &str) -> Vec<&str> {
    let values = ATTRIBUTES.iter().filter_map(|name| {
        let (_, rest) = tag.split_once(&format!(" {name}=\""))?;
        Some(rest.split_once('"')?.0)
    });
    values
        .filter(|value| value.starts_with('/') || value.starts_with('#'))
        .collect()
}

/// Place le chemin du site devant chaque adresse interne.
pub fn rebase(html: &str, base: &str) -> String {
    let mut parts = html.split('<');
    let mut output = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (tag, text) = part.split_once('>').unwrap_or((part, ""));
        let tag = ATTRIBUTES.iter().fold(tag.to_owned(), |tag, name| {
            tag.replace(&format!(" {name}=\"/"), &format!(" {name}=\"{base}/"))
        });
        output.push('<');
        output.push_str(&tag);
        if part.contains('>') {
            output.push('>');
        }
        output.push_str(text);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_les_adresses_et_jamais_le_texte() {
        let html = r##"<a href="/rust/">un href="/x"</a><img src="/a.svg"><a href="#b">"##;
        let expected =
            r##"<a href="/docs/rust/">un href="/x"</a><img src="/docs/a.svg"><a href="#b">"##;
        assert_eq!(rebase(html, "/docs"), expected);
        assert_eq!(rebase(html, ""), html);
    }

    #[test]
    fn refuse_un_lien_ou_une_ancre_absents() {
        let page = |content: &str| File {
            kind: "text/html; charset=utf-8",
            content: content.to_owned(),
        };
        let files = |content| BTreeMap::from([("/".to_owned(), page(content))]);
        assert!(check(&files(r##"<p id="a"><a href="/#a">"##)).is_ok());
        assert!(check(&files(r#"<a href="/perdu/">"#)).is_err());
        assert!(check(&files(r##"<a href="#perdu">"##)).is_err());
        let style = File {
            kind: "text/css; charset=utf-8",
            content: "a { mask: url(\"../icones/perdue.svg\"); }".to_owned(),
        };
        assert!(check(&BTreeMap::from([("/styles/a.css".to_owned(), style)])).is_err());
    }
}
