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
        match self {
            Self::Retrait => 0,
            Self::Domicile { kilometres } => 300 + 50 * kilometres,
            Self::Express => 1500,
        }
    }
}

impl Commande {
    /// Montant et frais, moins le bon de réduction.
    pub fn total(&self) -> u32 {
        let total = self.montant + self.livraison.frais();
        if let Some(bon) = self.bon {
            return total.saturating_sub(bon);
        }
        total
    }
}
