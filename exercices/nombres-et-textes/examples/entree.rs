fn main() {
    let age = 15;
    let accompagne = true;
    let majeur = age >= 18;
    println!("Majeur : {majeur}");
    println!("Peut entrer : {}", majeur || accompagne);
    println!("Doit être accompagné : {}", !majeur);
}
