use std::thread;

fn main() {
    let prix = [100, 200, 300, 400];
    thread::scope(|equipe| {
        let mut poignees = Vec::new();
        for morceau in prix.chunks(2) {
            poignees.push(equipe.spawn(move || morceau.iter().sum::<u32>()));
        }
        for poignee in poignees {
            println!("Un morceau : {}", poignee.join().unwrap_or(0));
        }
    });
    println!("La liste est toujours là : {} prix", prix.len());
}
