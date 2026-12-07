//! Day 4: The Great Sort
//!
//! Clementine can only pull so much. Help Pip load the sleigh well.
//!
//! Replace each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-04
//! ```

use std::cmp::Reverse;

/// The kinds of gift the Workshop makes. The same three as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, and how heavy it is.
///
/// Not every book weighs the same. A paperback is 1 kg, and an atlas is 4.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
}

impl Gift {
    /// Make a gift. (Already written for you.)
    pub fn new(kind: GiftKind, weight_kg: u32) -> Gift {
        Gift { kind, weight_kg }
    }
}

/// How a child has behaved this year. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// One child on the list. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

/// One wrapped present, and the child it's for. The same as Day 3.
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub child: Child,
    pub gift: Gift,
}

impl Present {
    /// Wrap a gift for a child. (Already written for you.)
    pub fn new(child: Child, gift: Gift) -> Present {
        Present { child, gift }
    }

    /// How heavy this present is, in kilograms: the weight of its gift.
    pub fn weight(&self) -> u32 {
        return self.gift.weight_kg;
    }
}

/// A sleigh, the reindeer pulling it, the most they can pull, and every
/// present loaded onto it.
#[derive(Debug, Clone, PartialEq)]
pub struct Sleigh {
    pub reindeer: String,
    pub max_kg: u32,
    pub presents: Vec<Present>,
}

impl Sleigh {
    /// Get an empty sleigh ready for a reindeer. (Already written for you.)
    pub fn new(reindeer: &str, max_kg: u32) -> Sleigh {
        Sleigh {
            reindeer: reindeer.to_string(),
            max_kg,
            presents: Vec::new(),
        }
    }
}

/// The presents piled up by the door, in the order they arrived: 45 of
/// them, and far too many for one trip. (Already written for you.)
pub fn pile() -> Vec<Present> {
    let mut presents = Vec::new();
    for (name, town, kind, weight_kg) in PILE {
        let child = Child {
            name: name.to_string(),
            town: town.to_string(),
            behaviour: Behaviour::Nice,
        };
        presents.push(Present::new(child, Gift::new(kind, weight_kg)));
    }
    presents
}

/// Who each present is for, where they live, and the gift.
const PILE: [(&str, &str, GiftKind, u32); 45] = [
    ("Zoë May", "Tromsø", GiftKind::Socks, 1),
    ("Ada", "Leeds", GiftKind::Book, 3),
    ("Kit", "Bury", GiftKind::Teddy, 2),
    ("Sam", "Lyon", GiftKind::Book, 4),
    ("Siobhán", "Cork", GiftKind::Teddy, 3),
    ("Élodie", "Oslo", GiftKind::Book, 2),
    ("Lucy", "Leeds", GiftKind::Socks, 1),
    ("Adam", "Bury", GiftKind::Book, 3),
    ("Theo", "Tromsø", GiftKind::Teddy, 2),
    ("Ivy", "Leeds", GiftKind::Book, 4),
    ("Maya", "Bury", GiftKind::Socks, 1),
    ("Ben", "Lyon", GiftKind::Teddy, 3),
    ("Cat", "Cork", GiftKind::Book, 3),
    ("Daniel", "Oslo", GiftKind::Book, 2),
    ("Eve", "Leeds", GiftKind::Teddy, 2),
    ("Fin", "Bury", GiftKind::Socks, 1),
    ("Gus", "Tromsø", GiftKind::Book, 4),
    ("Hannah", "Leeds", GiftKind::Teddy, 3),
    ("Emma", "Bury", GiftKind::Book, 1),
    ("Jack", "Lyon", GiftKind::Teddy, 2),
    ("Katie", "Cork", GiftKind::Book, 3),
    ("Lena", "Oslo", GiftKind::Socks, 1),
    ("Milo", "Leeds", GiftKind::Teddy, 3),
    ("Noah", "Bury", GiftKind::Book, 4),
    ("Oskar", "Tromsø", GiftKind::Book, 2),
    ("Poppy", "Leeds", GiftKind::Teddy, 2),
    ("Quinn", "Bury", GiftKind::Socks, 1),
    ("Rosa", "Lyon", GiftKind::Book, 3),
    ("Sophie", "Cork", GiftKind::Teddy, 3),
    ("Tess", "Oslo", GiftKind::Book, 4),
    ("Ruby", "Leeds", GiftKind::Teddy, 2),
    ("Grace", "Bury", GiftKind::Book, 3),
    ("Wren", "Tromsø", GiftKind::Socks, 1),
    ("Harry", "Leeds", GiftKind::Book, 2),
    ("Chloe", "Bury", GiftKind::Teddy, 3),
    ("Tom", "Lyon", GiftKind::Book, 4),
    ("Alice", "Cork", GiftKind::Teddy, 2),
    ("Bea", "Oslo", GiftKind::Socks, 1),
    ("Cal", "Leeds", GiftKind::Book, 3),
    ("Daisy", "Bury", GiftKind::Teddy, 2),
    ("Ezra", "Tromsø", GiftKind::Book, 3),
    ("Freya", "Leeds", GiftKind::Teddy, 5),
    ("George", "Bury", GiftKind::Book, 4),
    ("Hugo", "Lyon", GiftKind::Socks, 1),
    ("Iris", "Cork", GiftKind::Book, 4),
];

/// The total weight of every present on the sleigh, in kilograms.
pub fn total_weight(sleigh: &Sleigh) -> u32 {
    sleigh.presents.iter().map(|p| p.weight()).sum::<u32>()
}

/// The name of every child with a present on the sleigh, in the order
/// they were loaded.
pub fn names(sleigh: &Sleigh) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for p in &sleigh.presents {
        names.push(p.child.name.clone());
    }
    names
}

/// How many of these presents are books?
pub fn count_books(presents: &[Present]) -> usize {
    return presents
        .iter()
        .filter(|x| x.gift.kind == GiftKind::Book)
        .count();
}

/// Is there room on the sleigh for this present?
///
/// It fits if the sleigh's total weight plus the present's weight is no
/// more than `max_kg`. Exactly `max_kg` is fine.
pub fn fits(sleigh: &Sleigh, present: &Present) -> bool {
    return sleigh.presents.iter().map(|x| x.weight()).sum::<u32>() + present.weight()
        <= sleigh.max_kg;
}

/// Sort the presents so the heaviest come first.
///
/// Presents that weigh the same should stay in the order they were in.
pub fn heaviest_first(presents: Vec<Present>) -> Vec<Present> {
    let mut presents = presents.clone();
    presents.sort_by_key(|p| Reverse(p.weight()));
    presents
}

/// Load the sleigh, heaviest first, and return the presents that didn't
/// fit, in the order you tried them.
pub fn load_heaviest_first(sleigh: &mut Sleigh, presents: Vec<Present>) -> Vec<Present> {
    let mut left_over: Vec<Present> = Vec::new();

    let presents_sorted = heaviest_first(presents);
    for p in presents_sorted {
        if fits(sleigh, &p) {
            sleigh.presents.push(p);
            continue;
        }
        left_over.push(p)
    }

    left_over
}
