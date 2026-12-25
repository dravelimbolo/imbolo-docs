use std::panic;
use std::thread;

/// Additionne la liste en la partageant entre plusieurs fils.
pub fn somme(nombres: &[u64], fils: usize) -> u64 {
    let taille = nombres.len().div_ceil(fils).max(1);
    thread::scope(|equipe| {
        let mut poignees = Vec::new();
        for morceau in nombres.chunks(taille) {
            poignees.push(equipe.spawn(move || morceau.iter().sum::<u64>()));
        }
        let mut total = 0;
        for poignee in poignees {
            match poignee.join() {
                Ok(partie) => total += partie,
                Err(panique) => panic::resume_unwind(panique),
            }
        }
        total
    })
}
