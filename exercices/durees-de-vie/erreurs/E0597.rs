fn main() {
    let adresse;
    {
        let prenom = String::from("Awa");
        adresse = &prenom;
    }
    println!("{adresse}");
}
