fn main() {
    let prix = [120, 5900, 350, 8900];
    let total: u32 = prix
        .iter()
        .filter(|prix| **prix < 1000)
        .map(|prix| prix * 2)
        .sum();
    println!("Deux de chaque petit article : {total}");
}
