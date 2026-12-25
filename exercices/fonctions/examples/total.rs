fn total(prix: u32, nombre: u32) -> u32 {
    prix * nombre
}

fn main() {
    let pains = total(120, 3);
    let cafes = total(150, 2);
    println!("À payer : {} centimes", pains + cafes);
}
