fn main() {
    let temperature = 8;
    if temperature < 0 {
        println!("Attention au verglas");
    } else if temperature < 15 {
        println!("Prenez un manteau");
    } else {
        println!("Sortez sans manteau");
    }

    let boisson = if temperature < 15 {
        "un thé"
    } else {
        "un jus"
    };
    println!("Je vous sers {boisson}");
}
