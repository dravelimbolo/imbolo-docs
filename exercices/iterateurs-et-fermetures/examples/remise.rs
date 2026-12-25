fn main() {
    let remise = 10;
    let solder = |prix: u32| prix - prix * remise / 100;
    println!("{}", solder(5000));
    println!("{}", solder(1200));
}
