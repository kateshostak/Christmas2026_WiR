//! Day 2: Nice, Naughty, and It's Complicated
//!
//! Pip has a name and a town from each letter. Now each child needs a
//! proper record, with Bramble's verdict and a gift to go with it.
//!
//! Before anything else, add your first crates:
//!
//! ```text
//! cargo add serde --features derive
//! cargo add serde_json
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-02
//! ```
use std::num::FpCategory::Nan;

use serde::Serialize;

use crate::Behaviour::{Complicated, Naughty, Nice};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// What goes in the sack. Every child gets something!
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Gift {
    Teddy,
    Socks,
    Book,
}

/// One child on the list.
///
/// TODO: add three public fields: name, town, and behaviour
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

impl Behaviour {
    /// Describe a behaviour in words, for the new list
    pub fn describe(&self) -> String {
        match self {
            Behaviour::Nice => "nice".to_string(),
            Behaviour::Naughty => "naughty".to_string(),
            Behaviour::Complicated { reason } => format!("complicated: {}", reason.to_string()),
        }
    }
}

impl Child {
    /// Make a new `Child`.
    ///
    /// `name` and `town` come in as `&str`, but the struct stores `String`s.
    pub fn new(name: &str, town: &str, behaviour: Behaviour) -> Child {
        return Child {
            name: name.to_string(),
            town: town.to_string(),
            behaviour: behaviour,
        };
    }

    /// The record from Day 1: `"name: {name}, town: {town}"`.
    pub fn record(&self) -> String {
        return format!("name: {}, town: {}", self.name, self.town);
    }

    /// Juniper's gift rules:
    ///
    /// - `Nice` gets `Gift::Teddy`
    /// - `Naughty` gets `Gift::Socks`
    /// - `Complicated` (for any reason) gets `Gift::Book`
    ///
    /// Use a `match` on `self.behaviour`.
    pub fn gift(&self) -> Gift {
        match self.behaviour {
            Behaviour::Nice => Gift::Teddy,
            Behaviour::Naughty => Gift::Socks,
            Behaviour::Complicated { reason: _ } => Gift::Book,
        }
    }

    /// Save this child as JSON for the new system, using `serde_json`.
    pub fn to_json(&self) -> String {
        return serde_json::to_string(self).expect("");
    }
}
