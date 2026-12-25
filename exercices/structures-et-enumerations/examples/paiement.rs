enum Paiement {
    Especes { recu: u32 },
    Carte { fin: String },
    Ticket,
}

fn decrire(paiement: &Paiement) -> String {
    match paiement {
        Paiement::Especes { recu } => format!("{recu} centimes en espèces"),
        Paiement::Carte { fin } => format!("carte finissant par {fin}"),
        Paiement::Ticket => String::from("ticket restaurant"),
    }
}

fn main() {
    let carte = Paiement::Carte {
        fin: String::from("4242"),
    };
    println!("{}", decrire(&carte));
    println!("{}", decrire(&Paiement::Especes { recu: 2000 }));
    println!("{}", decrire(&Paiement::Ticket));
}
