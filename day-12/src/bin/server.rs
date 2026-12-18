//! The Workshop server.
//!
//! Run it with:
//!
//! ```text
//! cargo run -p day-12 --bin server
//! ```
//!
//! Then open http://127.0.0.1:7878 in your browser. Leave it running, and
//! use the `workshop` tool in another terminal.

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::response::Html;
use axum::routing::get;
use axum::{Form, Json, Router};

use day_12::{Behaviour, Child, Letter, LetterForm, Workshop, escape_html};

/// The Workshop, shared by every request. It's Day 11's tally board again:
/// `Arc` so every request can have it, `Mutex` so they take turns.
type SharedWorkshop = Arc<Mutex<Workshop>>;

/// The "Dear Santa" form. `include_str!` puts the file into the program
/// when it's compiled.
const LETTER_FORM: &str = include_str!("../../static/letter_form.html");

#[tokio::main]
async fn main() {
    let workshop: SharedWorkshop = Arc::new(Mutex::new(Workshop::open()));

    // The router says which function handles which request. Each `.route`
    // is a path, and what to do for each kind of request to it.
    let app = Router::new()
        .route("/", get(letter_form))
        .route("/letters", get(list_letters).post(send_letter))
        .route("/naughty", get(naughty_list))
        .route("/check/{town}/{name}", get(check))
        // TODO: add your routes here.
        .with_state(workshop);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:7878")
        .await
        .expect("couldn't use port 7878. Is the server already running, or is something else using that port?");
    println!("The Workshop is open at http://127.0.0.1:7878");
    axum::serve(listener, app)
        .await
        .expect("the server stopped");
}

/// `GET /`: the "Dear Santa" form.
///
/// A handler is an `async fn`. Whatever it returns is sent back. `Html`
/// tells the browser it's a web page.
async fn letter_form() -> Html<&'static str> {
    Html(LETTER_FORM)
}

/// `POST /letters`: a letter, sent from the form.
///
/// The arguments are **extractors**: axum looks at what each one asks for,
/// and fills it in from the request.
///
/// - `State(workshop)` is the shared Workshop, from `.with_state` above.
/// - `Form(form)` reads the form's boxes into a `LetterForm`. If something's
///   wrong (like an age that isn't a number), axum sends back an error, and
///   this function never runs.
async fn send_letter(
    State(workshop): State<SharedWorkshop>,
    Form(form): Form<LetterForm>,
) -> Html<String> {
    let letter = form.into_letter();
    let name = escape_html(&letter.name);

    // `lock` waits for our turn, like Day 11. The lock is given back at the
    // end of this line, so we never hold it for longer than we need to.
    workshop.lock().unwrap().letters.push(letter);

    Html(format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Thank you</title>\
         <p>Thank you, {name}! Your letter is on its way to the Workshop.</p>\
         <p><a href=\"/\">Write another letter</a></p>"
    ))
}

/// `GET /letters`: every letter, as JSON.
///
/// `Json` turns anything that's `Serialize` into JSON, like
/// `serde_json::to_string` did on Day 2.
async fn list_letters(State(workshop): State<SharedWorkshop>) -> Json<Vec<Letter>> {
    let letters = workshop.lock().unwrap().letters.clone();
    Json(letters)
}

fn get_behaviour(
    town: &str,
    name: &str,
    map: &HashMap<String, HashMap<String, Behaviour>>,
) -> Option<Behaviour> {
    map.get(town)?.get(name).cloned()
}

#[derive(Debug, Serialize, Deserialize)]

struct ChildResponse {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}
//return child response here
async fn check(
    State(workshop): State<SharedWorkshop>,
    Path((town, name)): Path<(String, String)>,
) -> Result<Json<ChildResponse>, StatusCode> {
    let beh = get_behaviour(&town, &name, &workshop.lock().unwrap().naughty_map.clone());
    match beh {
        Some(beh) => Ok(Json(ChildResponse {
            name: name,
            town: town,
            behaviour: beh,
        })),
        None => Err(StatusCode::NOT_FOUND),
    }
}

//naughty_check
async fn naughty_list(State(workshop): State<SharedWorkshop>) -> Json<Vec<Child>> {
    let naughty_list: Vec<Child> = workshop.lock().unwrap().naughty_list.clone();
    Json(naughty_list)
}
