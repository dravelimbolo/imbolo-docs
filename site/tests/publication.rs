//! Le site écrit fonctionne à la racine comme dans un sous-dossier.

#![allow(clippy::unwrap_used)]

use std::fs;

use site::{build, export, root};

fn page(address: &str, name: &str) -> String {
    let mut site = build(&root()).unwrap();
    address.clone_into(&mut site.settings.adresse);
    let directory = tempfile::tempdir().unwrap();
    export::write(&site, directory.path()).unwrap();
    assert!(
        export::write(&site, directory.path()).is_err(),
        "dossier déjà rempli"
    );
    fs::read_to_string(directory.path().join(name)).unwrap()
}

#[test]
fn suit_l_adresse_du_site() {
    let nested = page("https://exemple.test/docs", "rust/variables/index.html");
    assert!(nested.contains("href=\"/docs/styles/site.css\""));
    assert!(nested.contains("data-base=\"/docs/\""));
    assert!(!nested.contains("href=\"/rust/"));
    let own_domain = page("https://exemple.test", "404.html");
    assert!(own_domain.contains("href=\"/styles/site.css\""));
    // Une adresse inconnue garde le menu, quelle que soit sa profondeur.
    assert!(own_domain.contains("href=\"/rust/\""));
}

#[test]
fn cherche_aussi_dans_les_commandes_et_le_code() {
    let site = build(&root()).unwrap();
    let index: serde_json::Value =
        serde_json::from_str(&site.files["/index.json"].content).unwrap();
    for words in ["cargo run", "println!", "fw serve", "E0384", "bocal"] {
        let found = |lesson: &serde_json::Value| lesson["texte"].as_str().unwrap().contains(words);
        assert!(index.as_array().unwrap().iter().any(found), "{words}");
    }
}

#[test]
fn n_utilise_ni_ressource_externe_ni_code_dans_la_page() {
    let site = build(&root()).unwrap();
    for (path, file) in &site.files {
        if !file.kind.starts_with("text/html") {
            continue;
        }
        for forbidden in ["src=\"http", "<style", " style=\"", " onclick=", "<script>"] {
            assert!(!file.content.contains(forbidden), "{path} : {forbidden}");
        }
        assert!(file.content.contains("Content-Security-Policy"), "{path}");
        assert_eq!(file.content.matches("<h1").count(), 1, "{path}");
    }
}
