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
const SANTA_REF: &str = include_str!("../data/santa_reference_book_of_addresses.csv");
const CHIMNEYS: &str = include_str!("../data/chimney_record.csv");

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
pub struct Child {
    pub address: String,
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

impl Gift {
    fn paper(&self) -> Paper {
        match self {
            Gift::Teddy => Paper::Tissue,
            Gift::Bike => Paper::JustABow,
            _ => Paper::Plain,
        }
    }
    fn weigth(&self) -> u32 {
        match self {
            Gift::Socks => 1,
            Gift::Book => 3,
            Gift::Teddy => 2,
            Gift::Kite => 1,
            Gift::Bike => 12,
        }
    }

    fn width(&self) -> u32 {
        match self {
            Gift::Socks => 10,
            Gift::Book => 25,
            Gift::Teddy => 30,
            Gift::Kite => 80,
            Gift::Bike => 150,
        }
    }

    fn tag(&self) -> String {
        format!("{}, {}", self.to_string(), self.paper().to_string())
    }

    pub fn label(&self, name: &str) -> String {
        format!("For {}: {}", name, self.tag())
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
        _ => match_wish(wish, age),
    }
}

pub fn match_wish(wish: &Option<String>, age: u32) -> Gift {
    match wish {
        Some(what) => match match_gift(&what) {
            Some(g) => g,
            None => match_age(age),
        },
        //???
        None => match_age(age),
    }
}
pub fn match_age(age: u32) -> Gift {
    match age {
        ..=4 => Gift::Teddy,
        5..=8 => Gift::Book,
        9.. => Gift::Socks,
    }
}

pub fn match_gift(what: &str) -> Option<Gift> {
    //here case-insensetve!!
    if what.to_lowercase().contains("teddy") {
        return Some(Gift::Teddy);
    };
    if what.to_lowercase().contains("book") {
        return Some(Gift::Book);
    };
    if what.to_lowercase().contains("socks") {
        return Some(Gift::Socks);
    };
    if what.to_lowercase().contains("kite") {
        return Some(Gift::Kite);
    };
    if what.to_lowercase().contains("bike") {
        return Some(Gift::Bike);
    };

    None
}

// --- Present ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Present {
    pub what: Gift,
    pub childkey: ChildKey,
    pub weight: u32,
    pub width: u32,
    pub paper: Paper,
    pub label: String,
}

impl fmt::Display for Present {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "For {} from {}. Type: {}, weight: {}, width: {}, paper: {}",
            self.childkey.1, self.childkey.0, self.what, self.weight, self.width, self.paper
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Paper {
    Plain,
    Tissue,
    JustABow,
}

impl fmt::Display for Paper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Paper::Plain => write!(f, "wrapped in plain paper"),
            Paper::Tissue => write!(f, "wrapped in tissue paper"),
            Paper::JustABow => write!(f, "with a bow on top"),
        }
    }
}

//addresses
pub fn get_present_label(
    town: String,
    name: String,
    children: &HashMap<ChildKey, Child>,
) -> String {
    wrap_a_gift(get_gift(town.clone(), name.clone(), children), town, name).label
}

pub fn wrap_a_gift(gift: Gift, town: String, name: String) -> Present {
    //address = "" or get_address
    Present {
        what: gift.clone(),
        weight: gift.weigth(),
        width: gift.width(),
        paper: gift.paper(),
        label: gift.label(&name),
        childkey: (town, name),
    }
}

///-------- XSS -----------------------------------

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

// --- Sleigh -----------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sleigh {
    pub reindeer: String,
    pub max_kg: u32,
    pub presents: Vec<Present>,
}

pub fn weight_presents(presents: &Vec<Present>) -> u32 {
    presents.iter().map(|p| p.weight).sum::<u32>()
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

    pub fn total_presents(&self) -> usize {
        self.presents.len()
    }

    pub fn total_weight(&self) -> u32 {
        self.presents.iter().map(|p| p.weight).sum::<u32>()
    }
    pub fn fits(&self, present: &Present) -> bool {
        return self.presents.iter().map(|x| x.weight).sum::<u32>() + present.weight <= self.max_kg;
    }

    pub fn load_sleigh(
        &mut self,
        children: &HashMap<ChildKey, Child>,
        letters: &Vec<Letter>,
    ) -> Vec<Present> {
        let presents = all_presents(children, letters);
        for p in heaviest_first(presents) {
            if self.fits(&p) {
                self.presents.push(p);
                continue;
            }
        }

        self.presents.clone()
    }
}
pub fn all_presents(children: &HashMap<ChildKey, Child>, letters: &Vec<Letter>) -> Vec<Present> {
    let mut presents = Vec::new();
    for l in letters {
        match children.get(&(l.town.clone(), l.name.clone())) {
            Some(_ch) => {
                presents.push(wrap_a_gift(
                    get_gift(l.town.clone(), l.name.clone(), children),
                    l.town.clone(),
                    l.name.clone(),
                ));
            }
            None => continue,
        }
    }

    presents
}
/// Sort the presents so the heaviest come first.
///
/// Presents that weigh the same should stay in the order they were in.
pub fn heaviest_first(presents: Vec<Present>) -> Vec<Present> {
    let mut presents = presents.clone();
    presents.sort_by_key(|p| Reverse(p.weight));
    presents
}

// ---  Manifest -----------------------------------------------------------
//fn adress_to_width() -> HashMap<String, String> {}

// --- The Workshop -----------------------------------------------------------

/// Everything the Workshop knows. The server keeps one of these in an
/// `Arc<Mutex<Workshop>>`, shared by every request.
#[derive(Debug)]
pub struct Workshop {
    pub letters: Vec<Letter>,
    pub chimneys: ChimneyRecord,
    pub children: HashMap<ChildKey, Child>,
    pub sleigh: Sleigh,
    // TODO: as you build the pipeline, add what the Workshop needs to
    // remember. For example: the naughty list, the address book, the
    // chimney record, the wrapped presents, and what's on the sleigh.
}
fn get_children_info(lettters: &Vec<Letter>) -> HashMap<ChildKey, Child> {
    let naughty_map = get_naughty_map();
    let addresses = get_address();

    let tmp = lettters
        .iter()
        .map(|l| {
            let child = Child {
                age: l.age,
                wish: l.wish.clone(),
                address: addresses
                    .get(&(l.town.clone(), l.name.clone()))
                    .cloned()
                    .unwrap_or("".to_string()),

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
        });
    dbg!(tmp.len());

    tmp
}

pub fn get_address() -> HashMap<ChildKey, String> {
    csv::Reader::from_reader(SANTA_REF.as_bytes())
        .deserialize()
        .map(|l| {
            let (name, town, address): (String, String, String) =
                l.expect("data/santa_reference_book_of_addresses.csv should be valid");

            (town, name, address)
        })
        .fold(HashMap::new(), |mut addresses, (town, name, address)| {
            addresses.entry((town, name)).or_insert(address);
            addresses
        })
}
pub type ChimneyRecord = HashMap<String, Option<u32>>;

pub fn get_chimneys() -> ChimneyRecord {
    load_chimneys().expect("should be ok")
}

pub fn load_chimneys() -> Result<ChimneyRecord, csv::Error> {
    let mut chimneys = ChimneyRecord::new();

    for l in csv::Reader::from_reader(CHIMNEYS.as_bytes()).deserialize() {
        let (adr, size) = l?;
        chimneys.insert(adr, size);
    }

    Ok(chimneys)
}
#[derive(Serialize, Debug, Deserialize)]
pub struct ManifestResponse {
    pub presents_ok: Vec<String>,
    pub presents_needs_checking: Vec<Present>,
}
impl Workshop {
    /// Open the Workshop, with the letters that are already here.
    pub fn open() -> Workshop {
        let letters = sample_letters();
        Workshop {
            children: get_children_info(&letters),
            letters: letters,
            chimneys: get_chimneys(),
            sleigh: Sleigh {
                reindeer: "Clementine".to_string(),
                max_kg: 140,
                presents: Vec::new(),
            },
        }
    }

    pub fn update_children(&mut self) {
        self.children = get_children_info(&self.letters)
    }

    pub fn count_present_types(&self, what: Gift) -> usize {
        self.sleigh
            .presents
            .iter()
            .filter(|x| x.what == what)
            .count()
    }

    // fn count_present(&self) {
    //     println!("{}", self.count_present_types(Gift::Bike));
    //     println!("{}", self.count_present_types(Gift::Socks));
    //     println!("{}", self.count_present_types(Gift::Book));
    //     println!("{}", self.count_present_types(Gift::Teddy));
    //     println!("{}", self.count_present_types(Gift::Kite));
    // }

    pub fn manifest_sleigh(&mut self) -> (Vec<String>, Vec<Present>) {
        self.sleigh.load_sleigh(&self.children, &self.letters);

        // self.count_present();

        self.sleigh.presents.iter().fold(
            (Vec::new(), Vec::new()),
            |(mut manifest, mut needs_checking), present| {
                match self.manifest_present(present) {
                    Some(description) => {
                        manifest.push(format!("{}, {}", present.label, description));
                    }
                    _ => needs_checking.push(present.clone()),
                }

                (manifest, needs_checking)
            },
        )
    }

    pub fn manifest_present(&self, present: &Present) -> Option<String> {
        match self.describe_present(present) {
            Some(description) => Some(description),
            _ => None,
        }
    }

    pub fn describe_present(&self, present: &Present) -> Option<String> {
        let child = self.children.get(&present.childkey)?;

        if child.address == "" {
            return None;
        };

        match self.chimneys.get(&child.address) {
            Some(chim) => match *chim {
                Some(w) if w > present.width => Some(format!(
                    "will be delivered through the chimney at {}",
                    child.address
                )),
                _ => Some(format!(
                    "will be delivered through the front door at {}",
                    child.address
                )),
            },
            _ => Some(format!(
                "will be delivered through the front door at {}",
                child.address
            )),
        }
    }
    // child, their town, their wish, their behaviour, their present, and how far it's got
    pub fn overview(&self) -> Vec<String> {
        let mut res = Vec::new();
        for ((town, name), child) in &self.children {
            let present = wrap_a_gift(
                get_gift(town.to_string(), name.to_string(), &self.children),
                town.to_string(),
                name.to_string(),
            );

            let description = match self.manifest_present(&present) {
                Some(d) => d,
                _ => "will be delivered but the address needs checking!".to_string(),
            };

            res.push(format!(
                "{} from {} acted {} this year and will get {} that {}",
                name, town, child.behaviour, present.what, description
            ));
        }

        res
    }
}
