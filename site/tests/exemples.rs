//! Le code montré dans les leçons fait ce que le texte annonce.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Fichiers d'un sous-dossier de chaque exercice, avec l'extension demandée.
fn files(directory: &str, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for exercise in fs::read_dir(site::root().join("exercices")).unwrap() {
        let Ok(entries) = fs::read_dir(exercise.unwrap().path().join(directory)) else {
            continue;
        };
        found.extend(entries.map(|entry| entry.unwrap().path()));
    }
    found.retain(|path| path.extension().is_some_and(|found| found == extension));
    found.sort();
    assert!(!found.is_empty());
    found
}

fn name(path: &Path) -> &str {
    path.file_stem().unwrap().to_str().unwrap()
}

#[test]
fn chaque_exemple_affiche_le_resultat_annonce() {
    for source in files("examples", "rs") {
        let package = source.ancestors().nth(2).unwrap();
        let output = Command::new(env!("CARGO"))
            .args(["run", "--quiet", "--locked", "--example", name(&source)])
            .current_dir(package)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", source.display());
        let expected = fs::read_to_string(source.with_extension("txt")).unwrap();
        let shown = String::from_utf8(output.stdout).unwrap();
        assert_eq!(shown, expected, "{}", source.display());
    }
}

#[test]
fn chaque_erreur_montree_est_celle_du_compilateur() {
    let output_directory = tempfile::tempdir().unwrap();
    for source in files("erreurs", "rs") {
        let output = Command::new("rustc")
            .args(["--edition", "2024", "--emit", "metadata", "--out-dir"])
            .arg(output_directory.path())
            .arg(&source)
            .output()
            .unwrap();
        let message = String::from_utf8(output.stderr).unwrap();
        let expected = format!("error[{}]", name(&source));
        assert!(message.contains(&expected), "{expected} : {message}");
    }
}
