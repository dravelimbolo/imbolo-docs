fn main() {
    let mut liste = String::from("pain");
    let lecture = &liste;
    println!("Avant : {lecture}");
    liste.push_str(", lait");
    println!("Après : {liste}");
}
