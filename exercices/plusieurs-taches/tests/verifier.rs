use plusieurs_taches::somme;

#[test]
fn trouve_la_meme_somme_avec_un_ou_plusieurs_fils() {
    let nombres: Vec<u64> = (1..=1000).collect();
    for fils in [1, 2, 3, 8] {
        assert_eq!(somme(&nombres, fils), 500_500, "{fils} fils");
    }
}

#[test]
fn accepte_une_liste_vide() {
    assert_eq!(somme(&[], 4), 0);
}

#[test]
fn accepte_plus_de_fils_que_de_nombres() {
    assert_eq!(somme(&[5, 6], 10), 11);
}
