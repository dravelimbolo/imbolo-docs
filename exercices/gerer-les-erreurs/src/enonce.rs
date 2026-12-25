/// Ce qui empêche de rendre la monnaie.
#[derive(Debug, PartialEq)]
pub enum Probleme {
    PasUnNombre,
    BilletTropPetit { manque: u32 },
}

/// Rend la monnaie, en centimes, à partir de deux saisies.
pub fn rendre_monnaie(total: &str, billet: &str) -> Result<u32, Probleme> {
    todo!("payer {total} avec {billet}")
}
