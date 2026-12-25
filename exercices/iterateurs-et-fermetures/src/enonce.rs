/// Article d'un inventaire.
#[derive(Debug, PartialEq)]
pub struct Article {
    pub nom: String,
    pub prix: u32,
    pub stock: u32,
}

/// Prix multiplié par le stock, pour tous les articles.
pub fn valeur_du_stock(articles: &[Article]) -> u32 {
    todo!("additionner {} articles", articles.len())
}

/// Noms des articles sans stock.
pub fn epuises(articles: &[Article]) -> Vec<&str> {
    todo!("filtrer {} articles", articles.len())
}

/// Article en stock le plus cher.
pub fn le_plus_cher(articles: &[Article]) -> Option<&Article> {
    todo!("comparer {} articles", articles.len())
}
