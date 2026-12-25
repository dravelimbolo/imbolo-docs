use choisir_et_repeter::{prix_d_entree, semaines_d_economie};

#[test]
fn les_petits_entrent_gratuitement() {
    assert_eq!(prix_d_entree(0), 0);
    assert_eq!(prix_d_entree(3), 0);
}

#[test]
fn les_limites_sont_du_bon_cote() {
    assert_eq!(prix_d_entree(4), 500);
    assert_eq!(prix_d_entree(17), 500);
    assert_eq!(prix_d_entree(18), 900);
}

#[test]
fn compte_les_semaines() {
    assert_eq!(semaines_d_economie(900, 300), 3);
    assert_eq!(semaines_d_economie(1000, 300), 4);
}

#[test]
fn n_attend_pas_pour_une_entree_gratuite() {
    assert_eq!(semaines_d_economie(0, 300), 0);
}
