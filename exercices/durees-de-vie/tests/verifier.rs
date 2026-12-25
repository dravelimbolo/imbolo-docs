use durees_de_vie::{Surligneur, phrase_avec};

const TEXTE: &str = "Le roi dort. La reine lit. Le roi rêve.";

#[test]
fn trouve_la_premiere_phrase() {
    assert_eq!(phrase_avec(TEXTE, "roi"), Some("Le roi dort"));
    assert_eq!(phrase_avec(TEXTE, "chat"), None);
}

#[test]
fn surligne_toutes_les_phrases() {
    let surligneur = Surligneur { texte: TEXTE };
    assert_eq!(surligneur.surligner("roi"), ["Le roi dort", "Le roi rêve"]);
}

#[test]
fn la_reponse_survit_au_mot_et_au_surligneur() {
    let phrases = {
        let mot = String::from("reine");
        let surligneur = Surligneur { texte: TEXTE };
        surligneur.surligner(&mot)
    };
    assert_eq!(phrases, ["La reine lit"]);
}
