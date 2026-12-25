use iterateurs_et_fermetures::{Article, epuises, le_plus_cher, valeur_du_stock};

fn inventaire() -> Vec<Article> {
    let article = |nom: &str, prix, stock| Article {
        nom: nom.to_owned(),
        prix,
        stock,
    };
    vec![
        article("Lampe", 5900, 2),
        article("Tapis", 12500, 0),
        article("Vase", 3200, 3),
    ]
}

#[test]
fn additionne_la_valeur() {
    assert_eq!(valeur_du_stock(&inventaire()), 21400);
    assert_eq!(valeur_du_stock(&[]), 0);
}

#[test]
fn nomme_les_articles_epuises() {
    assert_eq!(epuises(&inventaire()), ["Tapis"]);
}

#[test]
fn ignore_les_articles_epuises() {
    let articles = inventaire();
    let trouve = le_plus_cher(&articles).map(|article| article.nom.as_str());
    assert_eq!(trouve, Some("Lampe"));
    assert_eq!(le_plus_cher(&[]), None);
}
