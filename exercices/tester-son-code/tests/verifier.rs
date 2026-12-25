use tester_son_code::est_bissextile;

#[test]
fn accepte_une_annee_divisible_par_quatre() {
    assert!(est_bissextile(2024));
}

#[test]
fn refuse_une_annee_ordinaire() {
    assert!(!est_bissextile(2023));
}

#[test]
fn refuse_un_siecle() {
    assert!(!est_bissextile(1900));
    assert!(!est_bissextile(2100));
}

#[test]
fn accepte_un_siecle_divisible_par_quatre_cents() {
    assert!(est_bissextile(2000));
}
