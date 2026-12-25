trait Decrire {
    fn decrire(&self) -> String;
}

struct Livre {
    titre: String,
}

struct Velo {
    vitesses: u32,
}

impl Decrire for Livre {
    fn decrire(&self) -> String {
        format!("le livre « {} »", self.titre)
    }
}

impl Decrire for Velo {
    fn decrire(&self) -> String {
        format!("un vélo à {} vitesses", self.vitesses)
    }
}

fn annoncer(objet: &impl Decrire) {
    println!("À vendre : {}", objet.decrire());
}

fn main() {
    annoncer(&Livre {
        titre: String::from("Contes"),
    });
    annoncer(&Velo { vitesses: 7 });
}
