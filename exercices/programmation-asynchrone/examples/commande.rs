use std::time::Duration;
use tokio::time::sleep;

async fn preparer(plat: &str) -> String {
    sleep(Duration::from_millis(20)).await;
    format!("{plat} prêt")
}

#[tokio::main]
async fn main() {
    println!("Commande envoyée");
    let plat = preparer("Poisson").await;
    println!("{plat}");
}
