use std::collections::BTreeMap;

fn main() {
    let mut repertoire = BTreeMap::new();
    repertoire.insert("Mina", "03 03 03 03 03");
    repertoire.insert("Awa", "01 01 01 01 01");

    if let Some(numero) = repertoire.get("Awa") {
        println!("Numéro d'Awa : {numero}");
    }
    for (nom, numero) in &repertoire {
        println!("{nom} : {numero}");
    }
}
