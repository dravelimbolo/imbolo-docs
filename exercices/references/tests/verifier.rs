use references::{ajouter, est_note};

#[test]
fn separe_les_articles() {
    let mut liste = String::new();
    ajouter(&mut liste, "pain");
    ajouter(&mut liste, "lait");
    assert_eq!(liste, "pain, lait");
}

#[test]
fn trouve_un_article_note() {
    assert!(est_note("pain, lait", "lait"));
    assert!(!est_note("pain, lait", "sucre"));
}

#[test]
fn ne_confond_pas_deux_mots_proches() {
    assert!(!est_note("laitue, pain", "lait"));
}
