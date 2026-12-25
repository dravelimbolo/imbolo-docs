/// Façon de recevoir une commande.
pub enum Livraison {
    Retrait,
    Domicile { kilometres: u32 },
    Express,
}

/// Commande à payer, en centimes.
pub struct Commande {
    pub montant: u32,
    pub livraison: Livraison,
    pub bon: Option<u32>,
}

impl Livraison {
    /// Frais en centimes.
    pub fn frais(&self) -> u32 {
        todo!("choisir les frais selon le cas")
    }
}

impl Commande {
    /// Montant et frais, moins le bon de réduction.
    pub fn total(&self) -> u32 {
        todo!("calculer le total")
    }
}
