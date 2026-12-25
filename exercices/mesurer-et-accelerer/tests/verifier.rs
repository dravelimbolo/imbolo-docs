use mesurer_et_accelerer::premier_doublon;

#[test]
fn trouve_le_premier_nombre_repete() {
    assert_eq!(premier_doublon(&[3, 7, 5, 7, 3]), Some(7));
}

#[test]
fn repond_non_sans_doublon() {
    assert_eq!(premier_doublon(&[1, 2, 3]), None);
    assert_eq!(premier_doublon(&[]), None);
}

#[test]
fn reste_rapide_avec_une_longue_liste() {
    let mut nombres: Vec<u64> = (0..200_000).collect();
    assert_eq!(premier_doublon(&nombres), None);
    nombres.push(199_999);
    assert_eq!(premier_doublon(&nombres), Some(199_999));
}
