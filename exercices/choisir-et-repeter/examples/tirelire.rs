fn main() {
    let mut tirelire = 0;
    let mut semaines = 0;
    while tirelire < 50 {
        tirelire += 15;
        semaines += 1;
    }
    println!("{tirelire} euros en {semaines} semaines");
}
