enum Paiement {
    Especes,
    Carte,
    Virement,
}

fn frais(paiement: Paiement) -> u32 {
    match paiement {
        Paiement::Especes => 0,
        Paiement::Carte => 30,
    }
}

fn main() {
    println!("{}", frais(Paiement::Virement));
}
