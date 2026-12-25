fn compter(texte: &str) -> usize {
    texte.chars().count()
}

fn main() {
    let livre = String::from("Contes");
    let lettres = compter(&livre);
    println!("« {livre} » a {lettres} lettres");
}
