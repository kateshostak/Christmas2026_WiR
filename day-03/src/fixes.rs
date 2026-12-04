//! Day 3, Part B: fix Pip's code
//!
//! Pip has written three little functions, and none of them compile.
//! Each broken version is inside a `/* ... */` comment, so it doesn't stop
//! the rest of the day from building.
//!
//! The README says what to do.

#[allow(unused_imports)] // these are used once you un-comment the snippets
use crate::{Behaviour, Child, Gift, Present, Sleigh, load_present};

/// Should wrap a teddy for Zoë, and return a gift tag for it along with the
/// present: `("A teddy for Zoë May", present)`.
pub fn fix_1_present_and_tag() -> (Present, String) {
    let zoe = Child {
        name: "Zoë May".to_string(),
        town: "Tromsø".to_string(),
        behaviour: Behaviour::Nice,
    };
    let present = Present::new(zoe, Gift::Teddy);
    let tag = format!("A teddy for {}", present.child.name);
    (present, tag)
}

/// Should load presents for Ada and Sam onto Clementine's sleigh, and
/// return how many are on it: `2`.
pub fn fix_2_load_two(ada: Child, sam: Child) -> usize {
    let mut sleigh = Sleigh::new("Clementine");
    load_present(&mut sleigh, Present::new(ada, Gift::Book));
    load_present(&mut sleigh, Present::new(sam, Gift::Socks));
    sleigh.presents.len()
}

/// Should return how many presents there are, and how many of them are books.
pub fn fix_3_count_books(presents: Vec<Present>) -> (usize, usize) {
    let mut books = 0;
    for present in &presents {
        if present.gift == Gift::Book {
            books += 1;
        }
    }
    (presents.len(), books)
}
