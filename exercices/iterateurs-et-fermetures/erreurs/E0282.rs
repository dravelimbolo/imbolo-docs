fn main() {
    let majuscules = ["awa", "louis"]
        .iter()
        .map(|nom| nom.to_uppercase())
        .collect();
    println!("{}", majuscules.len());
}
