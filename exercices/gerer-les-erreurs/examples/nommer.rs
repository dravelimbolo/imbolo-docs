#[derive(Debug)]
enum Refus {
    PasUnNombre,
    TropJeune { manque: u32 },
}

fn inscrire(age: &str) -> Result<u32, Refus> {
    let age: u32 = age.parse().map_err(|_| Refus::PasUnNombre)?;
    if age < 18 {
        return Err(Refus::TropJeune { manque: 18 - age });
    }
    Ok(age)
}

fn main() {
    for age in ["20", "16", "?"] {
        match inscrire(age) {
            Ok(age) => println!("Bienvenue, {age} ans"),
            Err(Refus::TropJeune { manque }) => println!("Revenez dans {manque} ans"),
            Err(refus) => println!("Refus : {refus:?}"),
        }
    }
}
