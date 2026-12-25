fn plus_long(premier: &str, second: &str) -> &str {
    if premier.len() >= second.len() {
        premier
    } else {
        second
    }
}

fn main() {
    println!("{}", plus_long("Libreville", "Oslo"));
}
