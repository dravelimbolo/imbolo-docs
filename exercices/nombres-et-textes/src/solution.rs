/// Écrit l'étiquette d'un produit, par exemple « Pain : 1,20 € ».
pub fn etiquette(produit: &str, prix_en_centimes: u32) -> String {
    let euros = prix_en_centimes / 100;
    let centimes = prix_en_centimes % 100;
    format!("{produit} : {euros},{centimes:02} €")
}
