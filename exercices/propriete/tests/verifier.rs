use propriete::{avec_double, signer};

#[test]
fn signe_la_lettre() {
    let lettre = String::from("À bientôt");
    assert_eq!(signer(lettre, "Mina"), "À bientôt, Mina");
}

#[test]
fn rend_deux_exemplaires() {
    let (original, copie) = avec_double(String::from("Bonjour"));
    assert_eq!(original, "Bonjour");
    assert_eq!(copie, "Bonjour");
}
