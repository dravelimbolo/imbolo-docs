fn une_par_une(nombres: &[u32], cherche: u32) -> u32 {
    let mut comparaisons = 0;
    for nombre in nombres {
        comparaisons += 1;
        if *nombre == cherche {
            break;
        }
    }
    comparaisons
}

fn en_coupant(nombres: &[u32], cherche: u32) -> u32 {
    let mut comparaisons = 0;
    let _place = nombres.binary_search_by(|nombre| {
        comparaisons += 1;
        nombre.cmp(&cherche)
    });
    comparaisons
}

fn main() {
    let nombres: Vec<u32> = (1..=1_000_000).collect();
    println!("Une par une : {}", une_par_une(&nombres, 1_000_000));
    println!("En coupant : {}", en_coupant(&nombres, 1_000_000));
}
