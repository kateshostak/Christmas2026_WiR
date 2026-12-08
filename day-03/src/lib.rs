//! Day 3: Who Has the Sleigh Key?
//!
//! Give or lend? Today we find out what all those `&`s have been about.
//!
//! Part A is in this file. Part B is in `src/fixes.rs`.
//! Replace each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-03
//! ```

pub mod fixes;

/// What goes in the sack. The same gifts as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Gift {
    Teddy,
    Socks,
    Book,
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

/// One wrapped present, and the child it's for.
///
/// Notice `child` is a whole `Child`, not just their name. When you wrap
/// a present, the child goes *into* it.
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub child: Child,
    pub gift: Gift,
}

impl Present {
    /// Wrap a gift for a child. (Already written for you.)
    ///
    /// `child: Child` (no `&`) means the child is **given** to the present.
    pub fn new(child: Child, gift: Gift) -> Present {
        Present { child, gift }
    }
}

/// A sleigh, the reindeer pulling it, and every present loaded onto it.
///
/// `presents` is a `Vec<Present>`: a list of presents that can grow.
#[derive(Debug, Clone, PartialEq)]
pub struct Sleigh {
    pub reindeer: String,
    pub presents: Vec<Present>,
}

impl Sleigh {
    /// Get an empty sleigh ready for a reindeer. (Already written for you.)
    pub fn new(reindeer: &str) -> Sleigh {
        Sleigh {
            reindeer: reindeer.to_string(),
            presents: Vec::new(),
        }
    }
}

/// The sleigh key. There is only one, so it deliberately can't be
/// cloned (notice there's no `Clone` in the `derive` line). It can only
/// ever be in one elf's hands at a time.
#[derive(Debug, PartialEq)]
pub struct SleighKey {
    pub holder: String,
}

// ---------------------------------------------------------------------------
// Part A: choose the right borrow
//
// Look closely at the type of each parameter.
// ---------------------------------------------------------------------------

/// Describe the sleigh without changing it:
/// `"{reindeer} is carrying {n} presents"`.
pub fn inspect_sleigh(sleigh: &Sleigh) -> String {
    return format!(
        "{} is carrying {} presents",
        sleigh.reindeer,
        sleigh.presents.len(),
    );
}

/// Put a present on the sleigh.
pub fn load_present(sleigh: &mut Sleigh, present: Present) {
    sleigh.presents.push(present);
}

/// Send the sleigh off: `"{reindeer} has left with {n} presents"`.
pub fn dispatch_sleigh(sleigh: Sleigh) -> String {
    return format!(
        "{} has left with {} presents",
        sleigh.reindeer,
        sleigh.presents.len()
    );
}

/// Hand the one-and-only sleigh key to someone new, and give it back.
pub fn hand_over_key(key: SleighKey, new_holder: &str) -> SleighKey {
    return SleighKey {
        holder: new_holder.to_string(),
    };
}
