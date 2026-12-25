use std::time::Duration;

use programmation_asynchrone::{avec_limite, les_deux};
use tokio::time::{Instant, sleep};

async fn repondre(texte: &str, secondes: u64) -> String {
    sleep(Duration::from_secs(secondes)).await;
    texte.to_owned()
}

#[tokio::test(start_paused = true)]
async fn attend_les_deux_en_meme_temps() {
    let depart = Instant::now();
    let (meteo, train) = les_deux(repondre("soleil", 3), repondre("25 €", 2)).await;
    assert_eq!((meteo.as_str(), train.as_str()), ("soleil", "25 €"));
    assert_eq!(depart.elapsed().as_secs(), 3);
}

#[tokio::test(start_paused = true)]
async fn rend_une_reponse_rapide() {
    let reponse = avec_limite(repondre("soleil", 1)).await;
    assert_eq!(reponse.as_deref(), Some("soleil"));
}

#[tokio::test(start_paused = true)]
async fn abandonne_une_reponse_trop_lente() {
    let depart = Instant::now();
    assert_eq!(avec_limite(repondre("soleil", 60)).await, None);
    assert_eq!(depart.elapsed().as_secs(), 2);
}
