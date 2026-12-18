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
use std::collections::HashMap;

//use clap::builder::Str;
use serde::{Deserialize, Serialize};

const SAMPLE_LETTERS: &str = include_str!("../data/letters.json");
const NAUGHTY_LIST: &str = include_str!("../data/naughty_list.csv");

// --- Letters ----------------------------------------------------------------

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
    town: &str,
    name: &str,
    map: &HashMap<String, HashMap<String, Behaviour>>,
) -> Option<Behaviour> {
    map.get(town)?.get(name).cloned()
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

pub fn get_naughty_map() -> HashMap<String, HashMap<String, Behaviour>> {
    let mut children = HashMap::new();

    for l in csv::Reader::from_reader(NAUGHTY_LIST.as_bytes()).deserialize() {
        let (name, town, behaviour, reason): (String, String, String, String) =
            l.expect("data/naughty_list.csv should be valid");
        let b = match_behaviour(&behaviour, reason).expect("data/naughty_list.csv should be valid");
        children
            .entry(town)
            .or_insert(HashMap::new())
            .entry(name)
            .or_insert(b);
    }

    children
}

pub fn get_naughty_list() -> Vec<Child> {
    let mut children = Vec::new();

    for l in csv::Reader::from_reader(NAUGHTY_LIST.as_bytes()).deserialize() {
        let (name, town, behaviour, reason): (String, String, String, String) =
            l.expect("data/naughty_list.csv should be valid");
        let b = match_behaviour(&behaviour, reason).expect("data/naughty_list.csv should be valid");
        children.push(Child {
            name: name,
            town: town,
            behaviour: b,
        });
    }

    children
}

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

// --- The Workshop -----------------------------------------------------------

/// Everything the Workshop knows. The server keeps one of these in an
/// `Arc<Mutex<Workshop>>`, shared by every request.
#[derive(Debug)]
pub struct Workshop {
    pub letters: Vec<Letter>,
    pub naughty_list: Vec<Child>,
    pub naughty_map: HashMap<String, HashMap<String, Behaviour>>, // TODO: as you build the pipeline, add what the Workshop needs to
                                                                  // remember. For example: the naughty list, the address book, the
                                                                  // chimney record, the wrapped presents, and what's on the sleigh.
}

impl Workshop {
    /// Open the Workshop, with the letters that are already here.
    pub fn open() -> Workshop {
        Workshop {
            letters: sample_letters(),
            naughty_list: get_naughty_list(),
            naughty_map: get_naughty_map(),
        }
    }
}
