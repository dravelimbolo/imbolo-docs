/// Ajoute la signature à la fin de la lettre.
pub fn signer(mut lettre: String, nom: &str) -> String {
    lettre.push_str(", ");
    lettre.push_str(nom);
    lettre
}

/// Rend l'original et une copie.
pub fn avec_double(lettre: String) -> (String, String) {
    let copie = lettre.clone();
    (lettre, copie)
}
