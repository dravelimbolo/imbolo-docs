use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn meteo() -> &'static str {
    sleep(Duration::from_secs(60)).await;
    "soleil"
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(20), meteo()).await {
        Ok(temps) => println!("Il fait {temps}"),
        Err(_) => println!("Météo indisponible, on continue sans elle"),
    }
}
