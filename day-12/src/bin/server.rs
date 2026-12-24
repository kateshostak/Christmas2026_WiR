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
use serde::Serialize;

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::response::Html;
use axum::routing::get;
use axum::{Form, Json, Router};

use day_12::{
    Letter, LetterForm, Present, Workshop, escape_html, get_behaviour, get_gift, get_present_label,
};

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
        .route("/check/{town}/{name}", get(check))
        .route("/choose/{town}/{name}", get(choose_gift))
        .route("/wrap/{town}/{name}", get(wrap))
        .route("/sleigh", get(show_loaded_presents))
        .route("/manifest", get(manifest))
        .route("/overview", get(show_overview))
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
    let mut workshop = workshop.lock().unwrap();
    workshop.letters.push(letter);
    workshop.update_children();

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

#[derive(Serialize)]
pub struct ManifestResponse {
    presents: Vec<String>,
    needs_checking: Vec<Present>,
}

async fn manifest(State(workshop): State<SharedWorkshop>) -> Json<ManifestResponse> {
    let (presents, needs_checking) = workshop.lock().unwrap().manifest_sleigh();
    Json(ManifestResponse {
        presents,
        needs_checking,
    })
}

async fn show_overview(State(workshop): State<SharedWorkshop>) -> Json<Vec<String>> {
    let overview = workshop.lock().unwrap().overview();
    Json(overview)
}

async fn show_loaded_presents(State(workshop): State<SharedWorkshop>) -> Json<Vec<Present>> {
    let mut workshop = workshop.lock().unwrap();
    let Workshop {
        sleigh,
        children,
        letters,
        ..
    } = &mut *workshop;

    Json(sleigh.load_sleigh(children, letters))
}

async fn check(
    State(workshop): State<SharedWorkshop>,
    Path((town, name)): Path<(String, String)>,
) -> Result<Json<String>, StatusCode> {
    match get_behaviour(
        town.clone(),
        name.clone(),
        &workshop.lock().unwrap().children,
    ) {
        Some(beh) => Ok(Json(format!(
            "{} from {} was {} this year.",
            town,
            name,
            beh.to_string()
        ))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn choose_gift(
    State(workshop): State<SharedWorkshop>,
    Path((town, name)): Path<(String, String)>,
) -> Json<String> {
    Json(format!(
        "{} from {} will get a {} for Xmas this year.",
        town.clone(),
        name.clone(),
        get_gift(town, name, &workshop.lock().unwrap().children).to_string(),
    ))
}

async fn wrap(
    State(workshop): State<SharedWorkshop>,
    Path((town, name)): Path<(String, String)>,
) -> Json<String> {
    Json(get_present_label(
        town,
        name,
        &workshop.lock().unwrap().children,
    ))
}
