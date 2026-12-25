fn main() {
    let mut liste = String::from("pain");
    let lecture = &liste;
    liste.push_str(", lait");
    println!("{lecture}");
}
