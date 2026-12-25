/// Première phrase du texte qui contient le mot.
pub fn phrase_avec<'a>(texte: &'a str, mot: &str) -> Option<&'a str> {
    for phrase in texte.split('.') {
        if phrase.contains(mot) {
            return Some(phrase.trim());
        }
    }
    None
}

/// Cherche des phrases dans un texte prêté.
pub struct Surligneur<'a> {
    pub texte: &'a str,
}

impl<'a> Surligneur<'a> {
    /// Toutes les phrases qui contiennent le mot.
    pub fn surligner(&self, mot: &str) -> Vec<&'a str> {
        let mut trouvees = Vec::new();
        for phrase in self.texte.split('.') {
            if phrase.contains(mot) {
                trouvees.push(phrase.trim());
            }
        }
        trouvees
    }
}
