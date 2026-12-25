fn main() {
    let mut panier = vec!["pain", "lait"];
    panier.push("sucre");
    for article in &panier {
        println!("À prendre : {article}");
    }
    println!("{} articles", panier.len());
}
