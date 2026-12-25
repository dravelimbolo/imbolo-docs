trait Decrire {
    fn decrire(&self) -> String;
}

struct Livre;
struct Velo;

impl Decrire for Livre {
    fn decrire(&self) -> String {
        String::from("un livre")
    }
}

impl Decrire for Velo {
    fn decrire(&self) -> String {
        String::from("un vélo")
    }
}

fn main() {
    let vitrine: Vec<Box<dyn Decrire>> = vec![Box::new(Livre), Box::new(Velo)];
    for objet in &vitrine {
        println!("En vitrine : {}", objet.decrire());
    }
}
