fn annoter(cahier: &mut String) {
    cahier.push_str(" [relu]");
}

fn main() {
    let mut cahier = String::from("Page 1");
    annoter(&mut cahier);
    println!("{cahier}");
}
