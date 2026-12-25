use std::thread;

fn main() {
    let riz = thread::spawn(|| "riz cuit");
    let sauce = thread::spawn(|| "sauce prête");
    let salade = "salade lavée";

    println!("{}", riz.join().unwrap_or("riz brûlé"));
    println!("{}", sauce.join().unwrap_or("sauce brûlée"));
    println!("{salade}");
}
