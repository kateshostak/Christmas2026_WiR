//! Day 5: The Missing Chimney
//!
//! Find where each child lives, check the chimney, and plan every delivery.
//!
//! Before you start, add the csv crate (see the Day 5 README):
//!
//! ```text
//! cargo add -p day-05 csv
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-05
//! ```
//!
//! The data lives in two files in the `data/` folder. Open them and have a look!

use serde::{Deserialize, Serialize};

/// The kinds of gift the Workshop makes. The same as Day 4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, how heavy it is, and now how wide it is too.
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

    /// How heavy this present is, in kilograms. (Already written for you:
    /// it's the one you wrote on Day 4.)
    pub fn weight(&self) -> u32 {
        self.gift.weight_kg
    }

    /// How wide this present is, in centimetres: the width of its gift.
    pub fn width(&self) -> u32 {
        self.gift.width_cm
    }
}

/// One row of `data/santa_reference_book_of_addresses.csv`.
///
/// TODO: the csv crate needs to be able to fill this in from a row of the
/// file. What does it need?
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AddressEntry {
    pub name: String,
    pub town: String,
    pub address: String,
}

/// One row of `data/chimney_record.csv`.
///
/// Some homes have no chimney, so their width is left empty in the file.
/// That's why `chimney_width_cm` is an `Option<u32>`: an empty field
/// becomes `None`.
///
/// TODO: the same as `AddressEntry`.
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

/// One planned delivery: which gift goes to which child, at which address,
/// and how it gets in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub gift: GiftKind,
    pub address: String,
    pub route: Route,
}

/// Read the reference book of addresses from the text of a CSV file.
///
/// The first line of the file is a header (`name,town,address`), and
/// every line after that is one `AddressEntry`.
///
/// Look at the csv crate's docs to find out how. Use `.expect("...")` if
/// something gives you back a `Result`. We'll handle errors properly on Day 6.
pub fn load_addresses(data: &str) -> Vec<AddressEntry> {
    let mut res: Vec<AddressEntry> = Vec::new();

    let mut rdr = csv::Reader::from_reader(data.as_bytes());
    for r in rdr.deserialize() {
        let adr: AddressEntry = r.expect("msg");
        res.push(adr);
    }

    res
}

/// Read the chimney record from the text of a CSV file.
///
/// The header is `address,chimney_width_cm`, and every line after that is
/// one `ChimneyEntry`.
pub fn load_chimneys(data: &str) -> Vec<ChimneyEntry> {
    let mut res: Vec<ChimneyEntry> = Vec::new();

    let mut rdr = csv::Reader::from_reader(data.as_bytes());
    for r in rdr.deserialize() {
        let chm: ChimneyEntry = r.expect("msg");
        res.push(chm);
    }

    res
}

/// Find a child's address in the reference book.
///
/// The name **and** the town must both match: there's more than one Sam!
/// If there's no match, return `None`.
pub fn find_address(book: &[AddressEntry], name: &str, town: &str) -> Option<String> {
    for adr in book {
        if (adr.name == name) & (adr.town == town) {
            return Some(adr.address.to_string());
        }
    }

    None
}

/// How wide is the chimney at this address?
///
/// There are two ways to get `None`:
///
/// - the address isn't in the chimney record at all, or
/// - it is, but its `chimney_width_cm` is `None` because it has no chimney.
pub fn chimney_width(records: &[ChimneyEntry], address: &str) -> Option<u32> {
    for r in records {
        if let Some(w) = r.chimney_width_cm {
            if address == r.address {
                return Some(w);
            }
        }
    }
    None
}

/// Can this present go down the chimney?
///
/// - If there's a chimney, and the present is no wider than it: `Route::Chimney`.
/// - Otherwise (no chimney, or the present is too wide): `Route::FrontDoor`.
pub fn route(present: &Present, chimney_width: Option<u32>) -> Route {
    match chimney_width {
        Some(w) if w >= present.width() => Route::Chimney,
        Some(_) => Route::FrontDoor,
        None => Route::FrontDoor,
    }
}

/// Plan the delivery of one present. If the child has no address, Santa
/// can't deliver it, so return `None`.
pub fn plan_delivery(
    present: &Present,
    book: &[AddressEntry],
    records: &[ChimneyEntry],
) -> Option<Delivery> {
    if let Some(adr) = find_address(book, &present.child.name, &present.child.town) {
        return Some(Delivery {
            child: present.child.name.clone(),
            gift: present.gift.kind.clone(),
            address: adr.clone(),
            route: route(present, chimney_width(records, &adr.clone())),
        });
    }
    None
}

/// Plan every delivery, and save the plan as JSON.
///
/// Presents that can't be delivered (no address) are left out.
pub fn delivery_plan_json(
    presents: &[Present],
    book: &[AddressEntry],
    records: &[ChimneyEntry],
) -> String {
    let mut res: Vec<Delivery> = Vec::new();
    for p in presents {
        if let Some(d) = plan_delivery(p, book, records) {
            res.push(d);
        }
    }

    serde_json::to_string(&res).expect("msg")
}
