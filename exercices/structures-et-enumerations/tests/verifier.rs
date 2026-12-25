use structures_et_enumerations::{Commande, Livraison};

#[test]
fn calcule_les_frais_de_chaque_cas() {
    assert_eq!(Livraison::Retrait.frais(), 0);
    assert_eq!(Livraison::Domicile { kilometres: 4 }.frais(), 500);
    assert_eq!(Livraison::Express.frais(), 1500);
}

#[test]
fn ajoute_les_frais_au_montant() {
    let commande = Commande {
        montant: 5900,
        livraison: Livraison::Express,
        bon: None,
    };
    assert_eq!(commande.total(), 7400);
}

#[test]
fn enleve_le_bon_sans_passer_sous_zero() {
    let commande = |bon| Commande {
        montant: 1000,
        livraison: Livraison::Retrait,
        bon: Some(bon),
    };
    assert_eq!(commande(300).total(), 700);
    assert_eq!(commande(5000).total(), 0);
}
