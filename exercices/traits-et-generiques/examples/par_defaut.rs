trait Payable {
    fn prix(&self) -> u32;

    fn prix_affiche(&self) -> String {
        format!("{},{:02} €", self.prix() / 100, self.prix() % 100)
    }
}

struct Livre;

impl Payable for Livre {
    fn prix(&self) -> u32 {
        1250
    }
}

fn main() {
    println!("{}", Livre.prix_affiche());
}
