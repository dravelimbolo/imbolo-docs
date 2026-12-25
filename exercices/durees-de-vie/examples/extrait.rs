struct Extrait<'a> {
    passage: &'a str,
    page: u32,
}

fn main() {
    let livre = String::from("Il était une fois. Un roi vivait seul.");
    let debut = Extrait {
        passage: livre.split('.').next().unwrap_or(""),
        page: 1,
    };
    println!("Page {} : {}", debut.page, debut.passage);
}
