use std::hint::black_box;
use std::time::Instant;

fn main() {
    let nombres: Vec<u64> = (1..=1_000_000).collect();
    let depart = Instant::now();
    let total: u64 = black_box(&nombres).iter().sum();
    eprintln!("Durée : {:?}", depart.elapsed());
    println!("Total : {total}");
}
