fn frais_de_livraison(commande: u32) -> u32 {
    if commande >= 5000 {
        return 0;
    }
    490
}

fn main() {
    println!("Pour 20 euros : {} centimes", frais_de_livraison(2000));
    println!("Pour 60 euros : {} centimes", frais_de_livraison(6000));
}
