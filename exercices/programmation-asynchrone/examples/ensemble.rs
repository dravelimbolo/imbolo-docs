use std::time::Duration;
use tokio::time::{Instant, sleep};

async fn preparer(plat: &'static str, duree: u64) -> &'static str {
    sleep(Duration::from_millis(duree)).await;
    println!("{plat} prêt");
    plat
}

#[tokio::main]
async fn main() {
    let depart = Instant::now();
    let (pain, cafe) = tokio::join!(preparer("Pain", 50), preparer("Café", 30));
    println!("Servis ensemble : {pain} et {cafe}");
    println!("Au moins 50 ms : {}", depart.elapsed().as_millis() >= 50);
}
