use std::collections::BTreeMap;

/// Nombre d'apparitions de chaque mot, en minuscules.
pub fn compter_les_mots(texte: &str) -> BTreeMap<String, usize> {
    let mut mots = BTreeMap::new();
    for mot in texte.split_whitespace() {
        let nombre = mots.entry(mot.to_lowercase()).or_insert(0);
        *nombre += 1;
    }
    mots
}

/// Premier mot parmi les plus longs.
pub fn mot_le_plus_long(texte: &str) -> Option<&str> {
    let mut trouve = None;
    let mut longueur = 0;
    for mot in texte.split_whitespace() {
        if mot.chars().count() > longueur {
            longueur = mot.chars().count();
            trouve = Some(mot);
        }
    }
    trouve
}
