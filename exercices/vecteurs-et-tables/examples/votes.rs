use std::collections::BTreeMap;

fn main() {
    let mut urne = BTreeMap::new();
    for choix in ["rust", "python", "rust", "rust"] {
        let voix = urne.entry(choix).or_insert(0);
        *voix += 1;
    }
    println!("{urne:?}");
}
