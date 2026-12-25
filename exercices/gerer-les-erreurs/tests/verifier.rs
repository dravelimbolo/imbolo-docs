use gerer_les_erreurs::{Probleme, rendre_monnaie};

#[test]
fn rend_la_monnaie() {
    assert_eq!(rendre_monnaie("360", "500"), Ok(140));
    assert_eq!(rendre_monnaie("500", "500"), Ok(0));
}

#[test]
fn dit_combien_il_manque() {
    let reponse = rendre_monnaie("700", "500");
    assert_eq!(reponse, Err(Probleme::BilletTropPetit { manque: 200 }));
}

#[test]
fn refuse_un_texte() {
    assert_eq!(rendre_monnaie("abc", "500"), Err(Probleme::PasUnNombre));
    assert_eq!(rendre_monnaie("360", ""), Err(Probleme::PasUnNombre));
}
