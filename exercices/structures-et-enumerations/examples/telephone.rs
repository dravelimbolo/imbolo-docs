struct Contact {
    nom: String,
    telephone: Option<String>,
}

fn main() {
    let awa = Contact {
        nom: String::from("Awa"),
        telephone: Some(String::from("01 02 03 04 05")),
    };
    let louis = Contact {
        nom: String::from("Louis"),
        telephone: None,
    };
    for contact in [awa, louis] {
        match contact.telephone {
            Some(numero) => println!("{} : {numero}", contact.nom),
            None => println!("{} : pas de téléphone", contact.nom),
        }
    }
}
