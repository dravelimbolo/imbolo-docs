use traits_et_generiques::{Abonnement, Livre, Payable, moins_cher, total};

const ANNEE: Abonnement = Abonnement {
    par_mois: 500,
    mois: 12,
};

#[test]
fn donne_le_prix_de_chaque_type() {
    assert_eq!(Livre { prix: 1250 }.prix(), 1250);
    assert_eq!(ANNEE.prix(), 6000);
}

#[test]
fn additionne_un_panier_melange() {
    let panier: Vec<Box<dyn Payable>> = vec![Box::new(Livre { prix: 1250 }), Box::new(ANNEE)];
    assert_eq!(total(&panier), 7250);
    assert_eq!(total(&[]), 0);
}

#[test]
fn trouve_le_moins_cher() {
    let livres = [Livre { prix: 900 }, Livre { prix: 700 }];
    assert_eq!(moins_cher(&livres), Some(&Livre { prix: 700 }));
    assert_eq!(moins_cher::<Livre>(&[]), None);
}
