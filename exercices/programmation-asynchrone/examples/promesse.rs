async fn cuisiner() -> &'static str {
    println!("Je cuisine");
    "Soupe"
}

#[tokio::main]
async fn main() {
    let promesse = cuisiner();
    println!("Rien n'a commencé");
    println!("{} servie", promesse.await);
}
