/// Ce qui se vend.
pub trait Payable {
    /// Prix en centimes.
    fn prix(&self) -> u32;
}

#[derive(Debug, PartialEq)]
pub struct Livre {
    pub prix: u32,
}

#[derive(Debug, PartialEq)]
pub struct Abonnement {
    pub par_mois: u32,
    pub mois: u32,
}

impl Payable for Livre {
    fn prix(&self) -> u32 {
        todo!("rendre le prix du livre")
    }
}

impl Payable for Abonnement {
    fn prix(&self) -> u32 {
        todo!("multiplier le prix par le nombre de mois")
    }
}

/// Somme des prix d'un panier mélangé.
pub fn total(panier: &[Box<dyn Payable>]) -> u32 {
    todo!("additionner {} prix", panier.len())
}

/// Premier élément parmi les moins chers.
pub fn moins_cher<T: Payable>(elements: &[T]) -> Option<&T> {
    todo!("comparer {} prix", elements.len())
}
