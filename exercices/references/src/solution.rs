/// Ajoute un article à la fin de la liste.
pub fn ajouter(liste: &mut String, article: &str) {
    if !liste.is_empty() {
        liste.push_str(", ");
    }
    liste.push_str(article);
}

/// Dit si l'article est déjà noté.
pub fn est_note(liste: &str, article: &str) -> bool {
    for note in liste.split(", ") {
        if note == article {
            return true;
        }
    }
    false
}
