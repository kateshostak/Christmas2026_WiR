//! Day 8: Counting Chimneys
//!
//! Today the reference book and the chimney record go into `HashMap`s, so
//! looking someone up is quick, and the town report goes into a `BTreeMap`,
//! so the towns always come out in order.
//!
//! csv, serde and serde_json are already added for you. Replace each
//! `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-08
//! ```

use std::{
    collections::{BTreeMap, HashMap},
    net::ToSocketAddrs,
};

use csv::Reader;
use serde::{Deserialize, Serialize};

/// The kinds of gift the Workshop makes. The same as Day 4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, how heavy it is, and how wide it is. The
/// same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
    pub width_cm: u32,
}

impl Gift {
    /// Make a gift. (Already written for you.)
    pub fn new(kind: GiftKind, weight_kg: u32, width_cm: u32) -> Gift {
        Gift {
            kind,
            weight_kg,
            width_cm,
        }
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

/// One wrapped present, and the child it's for. The same as Day 5.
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

    /// How heavy this present is, in kilograms. (Already written for you:
    /// it's the one you wrote on Day 4.)
    pub fn weight(&self) -> u32 {
        self.gift.weight_kg
    }

    /// How wide this present is, in centimetres. (Already written for you:
    /// it's the one you wrote on Day 5.)
    pub fn width(&self) -> u32 {
        self.gift.width_cm
    }
}

/// One row of `data/santa_reference_book_of_addresses.csv`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AddressEntry {
    pub name: String,
    pub town: String,
    pub address: String,
}

/// One row of `data/chimney_record.csv`. An empty width means no chimney.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ChimneyEntry {
    pub address: String,
    pub chimney_width_cm: Option<u32>,
}

/// How a present gets into a home.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Route {
    Chimney,
    FrontDoor,
}

/// One planned delivery. New today: the child's `town`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub town: String,
    pub gift: GiftKind,
    pub address: String,
    pub route: Route,
}

/// How many presents are going to one town, and how.
///
/// `Default` gives you a `TownCount` with every number set to `0`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TownCount {
    pub chimneys: usize,
    pub front_doors: usize,
    pub needs_checking: usize,
}

/// The reference book: (name, town) → address.
///
/// A `type` like this is a shorter name for a longer type.
pub type AddressBook = HashMap<(String, String), String>;

/// The chimney record: address → chimney width, if there is a chimney.
pub type ChimneyRecord = HashMap<String, Option<u32>>;

/// Read the reference book into a `HashMap`, keyed by (name, town).
///
/// Read the rows the same way as on Day 5. Each row is a `Result`, and
/// you know `?` now.
pub fn load_address_book(data: &str) -> Result<AddressBook, csv::Error> {
    let mut adr_book = AddressBook::new();

    for l in csv::Reader::from_reader(data.as_bytes()).deserialize() {
        let (name, town, adr) = l?;
        adr_book.insert((name, town), adr);
    }

    Ok(adr_book)
}

/// Read the chimney record into a `HashMap`, keyed by address.
pub fn load_chimneys(data: &str) -> Result<ChimneyRecord, csv::Error> {
    let mut chimneys = ChimneyRecord::new();

    for l in csv::Reader::from_reader(data.as_bytes()).deserialize() {
        let (adr, size) = l?;
        chimneys.insert(adr, size);
    }

    Ok(chimneys)
}

/// Look up a child's address in the book.
pub fn find_address(book: &AddressBook, name: &str, town: &str) -> Option<String> {
    book.get(&(name.to_string(), town.to_string())).cloned()
}

/// How wide is the chimney at this address? `None` if there's no chimney,
/// or if the address isn't in the record at all.
pub fn chimney_width(chimneys: &ChimneyRecord, address: &str) -> Option<u32> {
    chimneys.get(address).cloned()?
}

/// Can this present go down the chimney? The same as Day 5: down the
/// chimney if there is one and the present fits, otherwise the front door.
pub fn route(present: &Present, chimney_width: Option<u32>) -> Route {
    match chimney_width {
        Some(w) if w >= present.width() => Route::Chimney,
        Some(_) => Route::FrontDoor,
        None => Route::FrontDoor,
    }
}

/// Plan the delivery of one present, or `None` if the child isn't in the
/// book. Don't forget the new `town` field.
pub fn plan_delivery(
    present: &Present,
    book: &AddressBook,
    chimneys: &ChimneyRecord,
) -> Option<Delivery> {
    let adr = &find_address(book, &present.child.name, &present.child.town)?;
    let r = route(present, chimney_width(chimneys, adr));

    Some(Delivery {
        child: present.child.name.clone(),
        town: present.child.town.clone(),
        gift: present.gift.kind.clone(),
        address: adr.to_string(),
        route: r,
    })
}

/// How many presents are going to each town?
pub fn count_by_town(presents: &[Present]) -> BTreeMap<String, usize> {
    let mut counter = BTreeMap::new();
    for p in presents {
        counter
            .entry(p.child.town.to_string())
            .and_modify(|t| *t += 1)
            .or_insert(1);
    }
    counter
}
/// For each town: how many presents go down the chimney, how many go
/// through the front door, and how many children need checking (because
/// `plan_delivery` gave back `None`).
pub fn town_report(
    presents: &[Present],
    book: &AddressBook,
    chimneys: &ChimneyRecord,
) -> BTreeMap<String, TownCount> {
    let mut town_count_map: BTreeMap<String, TownCount> = BTreeMap::new();
    for p in presents {
        let (town, route) = match plan_delivery(p, book, chimneys) {
            Some(del) => (del.town, Some(del.route)),
            None => (p.child.town.clone(), None),
        };

        let tmp = town_count_map.entry(town).or_default();

        match route {
            Some(Route::Chimney) => tmp.chimneys += 1,
            Some(Route::FrontDoor) => tmp.front_doors += 1,
            None => tmp.needs_checking += 1,
        }
    }

    town_count_map
}

/// Save the report as JSON.
pub fn report_json(report: &BTreeMap<String, TownCount>) -> String {
    serde_json::to_string(report).expect("msg")
}
