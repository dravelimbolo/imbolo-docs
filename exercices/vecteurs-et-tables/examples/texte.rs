fn main() {
    let phrase = "un été très chaud";
    for mot in phrase.split_whitespace() {
        println!("{mot} : {} lettres", mot.chars().count());
    }
    println!("{}", phrase.to_uppercase());
}
