use std::sync::mpsc;
use std::thread;

fn main() {
    let (envoi, reception) = mpsc::channel();
    let cuisine = thread::spawn(move || {
        for plat in ["soupe", "poisson", "dessert"] {
            if envoi.send(plat).is_err() {
                break;
            }
        }
    });
    for plat in reception {
        println!("À servir : {plat}");
    }
    println!("Cuisine fermée : {}", cuisine.join().is_ok());
}
