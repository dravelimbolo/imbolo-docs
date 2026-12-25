/// Article d'un inventaire.
#[derive(Debug, PartialEq)]
pub struct Article {
    pub nom: String,
    pub prix: u32,
    pub stock: u32,
}

/// Prix multiplié par le stock, pour tous les articles.
pub fn valeur_du_stock(articles: &[Article]) -> u32 {
    articles
        .iter()
        .map(|article| article.prix * article.stock)
        .sum()
}

/// Noms des articles sans stock.
pub fn epuises(articles: &[Article]) -> Vec<&str> {
    articles
        .iter()
        .filter(|article| article.stock == 0)
        .map(|article| article.nom.as_str())
        .collect()
}

/// Article en stock le plus cher.
pub fn le_plus_cher(articles: &[Article]) -> Option<&Article> {
    articles
        .iter()
        .filter(|article| article.stock > 0)
        .max_by_key(|article| article.prix)
}
