fn relier(livre: String) -> String {
    format!("{livre}, couverture neuve")
}

fn main() {
    let livre = String::from("Contes");
    let livre = relier(livre);
    println!("{livre}");
}
