/// Rend la monnaie, en centimes, pour des pains payés avec un billet.
pub fn rendre_monnaie(prix_du_pain: u32, nombre: u32, billet: u32) -> u32 {
    let total = prix_du_pain * nombre;
    billet - total
}
