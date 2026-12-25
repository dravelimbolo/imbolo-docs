/// Montant à enlever, en centimes.
pub fn remise(prix: u32, pourcentage: u32) -> u32 {
    prix * pourcentage / 100
}

/// Prix à payer après la remise, en centimes.
pub fn prix_solde(prix: u32, pourcentage: u32) -> u32 {
    prix - remise(prix, pourcentage)
}
