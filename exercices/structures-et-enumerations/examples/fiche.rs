struct Produit {
    nom: String,
    prix: u32,
    stock: u32,
}

fn main() {
    let lampe = Produit {
        nom: String::from("Lampe"),
        prix: 5900,
        stock: 3,
    };
    println!("{} : {} centimes", lampe.nom, lampe.prix);
    println!("En stock : {}", lampe.stock);
}
