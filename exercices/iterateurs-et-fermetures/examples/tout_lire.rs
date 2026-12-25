fn lire(saisies: &[&str]) -> Result<Vec<u32>, String> {
    saisies
        .iter()
        .map(|saisie| {
            saisie
                .parse()
                .map_err(|_| format!("« {saisie} » n'est pas un nombre"))
        })
        .collect()
}

fn main() {
    println!("{:?}", lire(&["1", "2", "3"]));
    println!("{:?}", lire(&["1", "deux", "3"]));
}
