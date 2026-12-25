/// Dit si une année a un 29 février.
pub fn est_bissextile(annee: u32) -> bool {
    annee.is_multiple_of(4) && (!annee.is_multiple_of(100) || annee.is_multiple_of(400))
}
