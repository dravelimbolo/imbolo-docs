/// Ce qui empêche de rendre la monnaie.
#[derive(Debug, PartialEq)]
pub enum Probleme {
    PasUnNombre,
    BilletTropPetit { manque: u32 },
}

/// Rend la monnaie, en centimes, à partir de deux saisies.
pub fn rendre_monnaie(total: &str, billet: &str) -> Result<u32, Probleme> {
    let total: u32 = total.parse().map_err(|_| Probleme::PasUnNombre)?;
    let billet: u32 = billet.parse().map_err(|_| Probleme::PasUnNombre)?;
    if billet < total {
        return Err(Probleme::BilletTropPetit {
            manque: total - billet,
        });
    }
    Ok(billet - total)
}
