//! Règles d'écriture des textes du dépôt.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn texts(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            if !["target", ".git", "public", "maquettes"].contains(&name) {
                texts(&path, found);
            }
        } else if ["md", "toml", "html", "svg", "js", "css", "yml"]
            .iter()
            .any(|kind| path.extension().is_some_and(|found| found == *kind))
        {
            found.push(path);
        }
    }
}

fn is_emoji(character: char) -> bool {
    matches!(character, '\u{1F000}'..='\u{1FAFF}' | '\u{2600}'..='\u{27BF}')
}

#[test]
fn respecte_les_regles_d_ecriture() {
    let mut paths = Vec::new();
    texts(&site::root(), &mut paths);
    for path in paths {
        let text = fs::read_to_string(&path).unwrap();
        // Le symbole d'Imbolo est repris tel quel.
        let is_symbol = path.extension().is_some_and(|kind| kind == "svg");
        let is_markdown = path.extension().is_some_and(|kind| kind == "md");
        let mut is_code = false;
        for (index, line) in text.lines().enumerate() {
            let place = format!("{}:{}", path.display(), index + 1);
            assert!(
                is_symbol || !line.contains('\u{2014}'),
                "{place} : tiret cadratin"
            );
            assert!(!line.contains(is_emoji), "{place} : emoji");
            let start = line.trim_start();
            let is_bullet = ["- ", "* ", "+ "]
                .iter()
                .any(|mark| start.starts_with(mark));
            is_code ^= start.starts_with("```");
            assert!(
                !is_markdown || is_code || !is_bullet,
                "{place} : liste à puces"
            );
        }
    }
}
