struct Produit {
    prix: u32,
    stock: u32,
}

impl Produit {
    fn nouveau(prix: u32, stock: u32) -> Self {
        Self { prix, stock }
    }

    fn valeur_du_stock(&self) -> u32 {
        self.prix * self.stock
    }

    fn vendre(&mut self) {
        self.stock -= 1;
    }
}

fn main() {
    let mut lampe = Produit::nouveau(5900, 3);
    println!("Valeur : {}", lampe.valeur_du_stock());
    lampe.vendre();
    println!("Valeur : {}", lampe.valeur_du_stock());
}
