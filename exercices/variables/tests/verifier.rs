use variables::rendre_monnaie;

#[test]
fn rend_la_monnaie_sur_un_seul_pain() {
    assert_eq!(rendre_monnaie(120, 1, 500), 380);
}

#[test]
fn compte_tous_les_pains() {
    assert_eq!(rendre_monnaie(120, 3, 500), 140);
}

#[test]
fn ne_rend_rien_si_le_compte_est_juste() {
    assert_eq!(rendre_monnaie(250, 2, 500), 0);
}
