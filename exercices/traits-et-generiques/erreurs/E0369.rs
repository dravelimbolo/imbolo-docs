fn plus_grand<T>(premier: T, second: T) -> T {
    if premier > second { premier } else { second }
}

fn main() {
    println!("{}", plus_grand(12, 45));
}
