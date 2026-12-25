fn main() {
    let produit = "confiture";
    let mut etiquette = String::from(produit);
    etiquette.push_str(" de fraises");
    println!("{etiquette}");

    let phrase = format!("Pot de {etiquette}, 350 g");
    println!("{phrase}");
}
