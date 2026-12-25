use std::thread;

fn main() {
    let legume = String::from("carotte");
    let tache = thread::spawn(|| println!("J'épluche une {legume}"));
    tache.join().unwrap();
}
