use std::collections::HashSet;

/// Premier nombre déjà rencontré plus tôt dans la liste.
pub fn premier_doublon(nombres: &[u64]) -> Option<u64> {
    let mut vus = HashSet::with_capacity(nombres.len());
    nombres.iter().copied().find(|nombre| !vus.insert(*nombre))
}
