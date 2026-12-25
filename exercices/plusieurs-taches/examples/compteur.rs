use std::sync::Mutex;
use std::thread;

fn main() {
    let visiteurs = Mutex::new(0);
    thread::scope(|equipe| {
        for _ in 0..4 {
            equipe.spawn(|| {
                for _ in 0..1000 {
                    let mut nombre = visiteurs.lock().expect("aucune tâche ne panique");
                    *nombre += 1;
                }
            });
        }
    });
    let total = visiteurs.into_inner().expect("aucune tâche ne panique");
    println!("{total} visiteurs");
}
