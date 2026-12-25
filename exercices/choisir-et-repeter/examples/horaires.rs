fn main() {
    let jour = 6;
    let horaire = match jour {
        1..=5 => "ouvert de 8 h à 19 h",
        6 => "ouvert de 9 h à 13 h",
        7 => "fermé",
        _ => "ce jour n'existe pas",
    };
    println!("Samedi : {horaire}");
}
