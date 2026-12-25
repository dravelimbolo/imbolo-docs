use nombres_et_textes::etiquette;

#[test]
fn separe_les_euros_et_les_centimes() {
    assert_eq!(etiquette("Pain", 120), "Pain : 1,20 €");
}

#[test]
fn garde_le_zero_devant_les_centimes() {
    assert_eq!(etiquette("Lait", 105), "Lait : 1,05 €");
}

#[test]
fn accepte_un_prix_de_moins_d_un_euro() {
    assert_eq!(etiquette("Bonbon", 10), "Bonbon : 0,10 €");
}
