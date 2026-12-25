use fonctions::{prix_solde, remise};

#[test]
fn calcule_la_remise() {
    assert_eq!(remise(5000, 20), 1000);
}

#[test]
fn enleve_la_remise_du_prix() {
    assert_eq!(prix_solde(5000, 20), 4000);
}

#[test]
fn ne_change_rien_sans_remise() {
    assert_eq!(prix_solde(5000, 0), 5000);
}

#[test]
fn peut_offrir_l_article() {
    assert_eq!(prix_solde(5000, 100), 0);
}
