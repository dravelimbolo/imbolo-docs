fn lire_age(saisie: &str) -> Result<u32, String> {
    match saisie.parse::<u32>() {
        Ok(age) => Ok(age),
        Err(_) => Err(format!("« {saisie} » n'est pas un âge")),
    }
}

fn main() {
    for saisie in ["34", "trente"] {
        match lire_age(saisie) {
            Ok(age) => println!("Vous avez {age} ans"),
            Err(message) => println!("Erreur : {message}"),
        }
    }
}
