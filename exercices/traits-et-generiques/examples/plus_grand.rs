fn plus_grand<T: PartialOrd>(elements: &[T]) -> Option<&T> {
    let mut trouve = elements.first()?;
    for element in elements {
        if element > trouve {
            trouve = element;
        }
    }
    Some(trouve)
}

fn main() {
    println!("{:?}", plus_grand(&[12, 45, 7]));
    println!("{:?}", plus_grand(&["mangue", "ananas"]));
    println!("{:?}", plus_grand::<u32>(&[]));
}
