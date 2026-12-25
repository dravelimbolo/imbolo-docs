fn plus_long<'a>(premier: &'a str, second: &'a str) -> &'a str {
    if premier.len() >= second.len() {
        premier
    } else {
        second
    }
}

fn main() {
    let ville = String::from("Libreville");
    let resultat = plus_long(&ville, "Oslo");
    println!("Le plus long : {resultat}");
}
