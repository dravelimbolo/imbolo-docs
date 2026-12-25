use vecteurs_et_tables::{compter_les_mots, mot_le_plus_long};

#[test]
fn compte_sans_tenir_compte_des_majuscules() {
    let mots = compter_les_mots("Le chat et le chien");
    assert_eq!(mots.get("le"), Some(&2));
    assert_eq!(mots.get("chat"), Some(&1));
    assert_eq!(mots.len(), 4);
}

#[test]
fn trouve_le_mot_le_plus_long() {
    assert_eq!(mot_le_plus_long("un été à Dakar"), Some("Dakar"));
}

#[test]
fn garde_le_premier_en_cas_d_egalite() {
    assert_eq!(mot_le_plus_long("chat lion ours"), Some("chat"));
}

#[test]
fn accepte_un_texte_vide() {
    assert!(compter_les_mots("").is_empty());
    assert_eq!(mot_le_plus_long("  "), None);
}
