async fn preparer() -> &'static str {
    "Poisson prêt"
}

fn main() {
    println!("{}", preparer().await);
}
