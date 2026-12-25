fn main() {
    let trouve = [12, 7, 30, 41].iter().find(|age| {
        println!("Je regarde {age}");
        **age >= 18
    });
    println!("Premier adulte : {trouve:?}");
}
