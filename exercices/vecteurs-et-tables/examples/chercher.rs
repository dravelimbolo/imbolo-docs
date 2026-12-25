fn main() {
    let mut podium = vec!["Awa", "Louis"];
    podium.push("Mina");
    println!("Première place : {}", podium[0]);
    for place in [1, 7] {
        match podium.get(place) {
            Some(nom) => println!("Place {place} : {nom}"),
            None => println!("Place {place} : personne"),
        }
    }
}
