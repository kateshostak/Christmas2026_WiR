//! Day 12: Christmas Eve
//!
//! This library is shared by the two programs in `src/bin/`:
//!
//! - `server`: the Workshop's web server, built with axum.
//! - `workshop`: the elves' command-line tool, built with clap, which talks
//!   to the server.
//!
//! Anything both of them need, like the `Letter` type, goes here. As you
//! build the pipeline, this is where most of your code will go too.

use core::fmt;
use std::cmp::Reverse;
use std::collections::HashMap;

//use clap::builder::Str;
use serde::{Deserialize, Serialize};

const SAMPLE_LETTERS: &str = include_str!("../data/letters.json");
const NAUGHTY_LIST: &str = include_str!("../data/naughty_list.csv");

// --- Letter ----------------------------------------------------------------

/// One letter to Santa.
///
/// It's `Serialize` so the server can send it as JSON, and `Deserialize` so
/// the `workshop` tool can read that JSON back in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub name: String,
    pub town: String,
    pub age: u32,
    /// What they'd like. Not everyone says.
    pub wish: Option<String>,
}

/// What the "Dear Santa" form sends. An empty box on a form arrives as an
/// empty string, not as nothing, so `wish` is a `String` here.
#[derive(Debug, Deserialize)]
pub struct LetterForm {
    pub name: String,
    pub town: String,
    pub age: u32,
    pub wish: String,
}

impl LetterForm {
    /// Tidy the form up into a `Letter`. An empty wish becomes `None`.
    pub fn into_letter(self) -> Letter {
        let wish = self.wish.trim();
        Letter {
            name: self.name.trim().to_string(),
            town: self.town.trim().to_string(),
            age: self.age,
            wish: if wish.is_empty() {
                None
            } else {
                Some(wish.to_string())
            },
        }
    }
}

/// The letters that had already arrived before the form went up, from
/// `data/letters.json`.
pub fn sample_letters() -> Vec<Letter> {
    serde_json::from_str(SAMPLE_LETTERS).expect("data/letters.json should be valid")
}

// --- Behaviour ----------------------------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

impl fmt::Display for Behaviour {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Behaviour::Nice => write!(f, "nice"),
            Behaviour::Naughty => write!(f, "naughty"),
            Behaviour::Complicated { reason } => write!(f, "complicated because: {reason}"),
        }
    }
}

pub fn get_behaviour(
    town: String,
    name: String,
    children: &HashMap<ChildKey, Child>,
) -> Option<Behaviour> {
    children.get(&(town, name)).map(|ch| ch.behaviour.clone())
}

//&str since we only need to read
//by using enum here we can prevent some mistakes in that could be in the data itself(say "ncie" instead of "nice")
pub fn match_behaviour(b: &str, r: String) -> Result<Behaviour, String> {
    match b {
        "nice" => Ok(Behaviour::Nice),
        "naughty" => Ok(Behaviour::Naughty),
        "complicated" => Ok(Behaviour::Complicated { reason: r }),
        _ => Err(format!("invalid behaviour: {b}")),
    }
}

type ChildKey = (String, String);

pub fn get_naughty_map() -> HashMap<ChildKey, Behaviour> {
    csv::Reader::from_reader(NAUGHTY_LIST.as_bytes())
        .deserialize()
        .map(|l| {
            let (name, town, behaviour, reason): (String, String, String, String) =
                l.expect("data/naughty_list.csv should be valid");
            let behaviour =
                match_behaviour(&behaviour, reason).expect("data/naughty_list.csv should be valid");

            (town, name, behaviour)
        })
        .fold(
            HashMap::new(),
            |mut naughty_map, (town, name, behaviour)| {
                naughty_map.entry((town, name)).or_insert(behaviour);
                naughty_map
            },
        )
}

// --- Child ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]

//mega structure with all the info about child!!
pub struct Child {
    // pub address: String,
    pub age: u32,
    pub wish: Option<String>,
    pub behaviour: Behaviour,
}
// --- Gift ----------------------------------------------------------------
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Gift {
    Teddy,
    Book,
    Socks,
    Kite,
    Bike,
}

impl fmt::Display for Gift {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Gift::Teddy => write!(f, "a teddy"),
            Gift::Book => write!(f, "book"),
            Gift::Socks => write!(f, "a pair of socks"),
            Gift::Kite => write!(f, "a kite"),
            Gift::Bike => write!(f, "a bike"),
        }
    }
}

fn get_paper(gift: &Gift) -> Paper {
    match gift {
        Gift::Teddy => Paper::Tissue,
        Gift::Bike => Paper::JustABow,
        _ => Paper::Plain,
    }
}

fn get_weigth(gift: &Gift) -> u32 {
    match gift {
        Gift::Socks => 1,
        Gift::Book => 3,
        Gift::Teddy => 2,
        Gift::Kite => 1,
        Gift::Bike => 12,
    }
}

fn get_width(gift: &Gift) -> u32 {
    match gift {
        Gift::Socks => 10,
        Gift::Book => 25,
        Gift::Teddy => 30,
        Gift::Kite => 80,
        Gift::Bike => 150,
    }
}

pub fn get_gift(town: String, name: String, children: &HashMap<ChildKey, Child>) -> Gift {
    match children.get(&(town, name)) {
        None => Gift::Socks,
        Some(ch) => chose_gift(&ch.behaviour, ch.age, &ch.wish),
    }
}

pub fn chose_gift(beh: &Behaviour, age: u32, wish: &Option<String>) -> Gift {
    match beh {
        Behaviour::Naughty => match_age(age),
        _ => match_wish(wish),
    }
}

pub fn match_gift(what: &str) -> Option<Gift> {
    if what.contains("teddy") {
        return Some(Gift::Teddy);
    };
    if what.contains("book") {
        return Some(Gift::Book);
    };
    if what.contains("socks") {
        return Some(Gift::Socks);
    };
    if what.contains("kite") {
        return Some(Gift::Kite);
    };
    if what.contains("bike") {
        return Some(Gift::Bike);
    };

    None
}

pub fn match_wish(wish: &Option<String>) -> Gift {
    match wish {
        Some(what) => match match_gift(&what) {
            Some(g) => g,
            None => Gift::Socks,
        },
        None => Gift::Socks,
    }
}
pub fn match_age(age: u32) -> Gift {
    match age {
        ..=4 => Gift::Teddy,
        5..=8 => Gift::Book,
        9.. => Gift::Socks,
    }
}

pub fn get_present_label(
    town: String,
    name: String,
    children: &HashMap<ChildKey, Child>,
) -> String {
    wrap_a_gift(get_gift(town, name.clone(), children), &name).label
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Present {
    pub what: Gift,
    pub weight: u32,
    pub width: u32,
    pub paper: Paper,
    pub label: String,
}

pub fn wrap_a_gift(gift: Gift, name: &str) -> Present {
    Present {
        what: gift.clone(),
        weight: get_weigth(&gift),
        width: get_width(&gift),
        paper: get_paper(&gift),
        label: gift_tag(name, &gift),
    }
}

fn get_label(gift: &Gift) -> String {
    format!("{}, {}", gift.to_string(), get_paper(gift).to_string())
}

pub fn gift_tag(name: &str, gift: &Gift) -> String {
    format!("For {}: {}", name, get_label(gift))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Paper {
    Plain,
    Tissue,
    JustABow,
}

impl fmt::Display for Paper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // `write!` works like `format!`, but writes into `f`.
        match self {
            Paper::Plain => write!(f, "wrapped in plain paper"),
            Paper::Tissue => write!(f, "wrapped in tissue paper"),
            Paper::JustABow => write!(f, "with a bow on top"),
        }
    }
}

//load sleigh{
//for every letter ->get_gift
//for every gift ->get_label
//load
//}

/// Make text safe to put in a web page. Without this, a child called
/// `<script>` could run code in the elves' browsers. Use it on anything a
/// child typed before you put it in some HTML.
pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

//

// --- Sleigh -----------------------------------------------------------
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

// The total weight of every present on the sleigh, in kilograms.
pub fn total_weight(sleigh: &Sleigh) -> u32 {
    sleigh.presents.iter().map(|p| p.weight).sum::<u32>()
}

pub fn fits(sleigh: &Sleigh, present: &Present) -> bool {
    return sleigh.presents.iter().map(|x| x.weight).sum::<u32>() + present.weight <= sleigh.max_kg;
}

/// Sort the presents so the heaviest come first.
///
/// Presents that weigh the same should stay in the order they were in.
pub fn heaviest_first(presents: Vec<Present>) -> Vec<Present> {
    let mut presents = presents.clone();
    presents.sort_by_key(|p| Reverse(p.weight));
    presents
}

/// Load the sleigh, heaviest first, and return the presents that didn't
/// fit, in the order you tried them.
pub fn load_heaviest_first(
    sleigh: &mut Sleigh,
    children: &HashMap<ChildKey, Child>,
) -> Vec<Present> {
    let presents = children.iter().fold(Vec::new(), |mut acc, (town_name, _)| {
        acc.push(wrap_a_gift(
            get_gift(town_name.0.clone(), town_name.1.clone(), children),
            &town_name.0,
        ));
        acc
    });

    dbg!(&presents);
    //let presents_sorted = heaviest_first(presents);
    for p in heaviest_first(presents) {
        if fits(sleigh, &p) {
            sleigh.presents.push(p);
            continue;
        }
    }

    sleigh.presents.clone()
}

// --- The Workshop -----------------------------------------------------------

/// Everything the Workshop knows. The server keeps one of these in an
/// `Arc<Mutex<Workshop>>`, shared by every request.
#[derive(Debug)]
pub struct Workshop {
    pub letters: Vec<Letter>,
    //pub naughty_map: HashMap<String, HashMap<String, Behaviour>>,
    pub children: HashMap<ChildKey, Child>,
    pub sleigh: Sleigh,
    // TODO: as you build the pipeline, add what the Workshop needs to
    // remember. For example: the naughty list, the address book, the
    // chimney record, the wrapped presents, and what's on the sleigh.
}

fn get_children_info(lettters: &Vec<Letter>) -> HashMap<ChildKey, Child> {
    let naughty_map = get_naughty_map();

    lettters
        .iter()
        .map(|l| {
            let child = Child {
                age: l.age,
                wish: l.wish.clone(),
                behaviour: naughty_map
                    .get(&(l.town.clone(), l.name.clone()))
                    .cloned()
                    .unwrap_or(Behaviour::Nice),
            };
            ((l.town.clone(), l.name.clone()), child)
        })
        .fold(HashMap::new(), |mut children, (child_key, child)| {
            children.entry(child_key).or_insert(child);

            children
        })
}

impl Workshop {
    /// Open the Workshop, with the letters that are already here.
    pub fn open() -> Workshop {
        let letters = sample_letters();
        Workshop {
            children: get_children_info(&letters),
            letters: letters,
            sleigh: Sleigh {
                reindeer: "Clementine".to_string(),
                max_kg: 140,
                presents: Vec::new(),
            },
            //naughty_map: get_naughty_map(),
        }
    }
}
