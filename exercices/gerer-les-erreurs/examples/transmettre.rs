use std::num::ParseIntError;

fn additionner(premier: &str, second: &str) -> Result<u32, ParseIntError> {
    let premier: u32 = premier.parse()?;
    let second: u32 = second.parse()?;
    Ok(premier + second)
}

fn main() {
    println!("{:?}", additionner("12", "30"));
    println!("Erreur : {}", additionner("12", "x").is_err());
}
