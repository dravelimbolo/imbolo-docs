/// Prix d'une entrée selon l'âge, en centimes.
pub fn prix_d_entree(age: u32) -> u32 {
    match age {
        0..=3 => 0,
        4..=17 => 500,
        _ => 900,
    }
}

/// Nombre de semaines pour atteindre un prix. `par_semaine` est supérieur à zéro.
pub fn semaines_d_economie(prix: u32, par_semaine: u32) -> u32 {
    let mut economies = 0;
    let mut semaines = 0;
    while economies < prix {
        economies += par_semaine;
        semaines += 1;
    }
    semaines
}
