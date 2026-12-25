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
        self.prix
    }
}

impl Payable for Abonnement {
    fn prix(&self) -> u32 {
        self.par_mois * self.mois
    }
}

/// Somme des prix d'un panier mélangé.
pub fn total(panier: &[Box<dyn Payable>]) -> u32 {
    let mut total = 0;
    for element in panier {
        total += element.prix();
    }
    total
}

/// Premier élément parmi les moins chers.
pub fn moins_cher<T: Payable>(elements: &[T]) -> Option<&T> {
    let mut trouve = elements.first()?;
    for element in elements {
        if element.prix() < trouve.prix() {
            trouve = element;
        }
    }
    Some(trouve)
}
