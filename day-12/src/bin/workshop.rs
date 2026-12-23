//! `workshop`: the elves' tool for talking to the Workshop server.
//!
//! Start the server first, in another terminal. Then:
//!
//! ```text
//! cargo run -p day-12 --bin workshop -- --help
//! cargo run -p day-12 --bin workshop -- letters
//! ```
//!
//! Everything after the `--` goes to `workshop`, not to `cargo`.

use clap::{Parser, Subcommand};
use reqwest::Url;

use day_12::Letter;

// clap reads this struct, and the `///` doc comments on it, and builds the
// command line (and its `--help`) for you. Whatever you write in a `///`
// comment here shows up in `--help`.

/// The elves' tool for talking to the Workshop server.
#[derive(Parser)]
#[command(name = "workshop")]
struct Cli {
    /// Where the Workshop server is running.
    #[arg(long, default_value = "http://127.0.0.1:7878")]
    server: String,

    #[command(subcommand)]
    command: Command,
}

/// Each variant is a subcommand: `workshop letters`, and so on.
#[derive(Subcommand)]
enum Command {
    /// List every letter that's arrived.
    Letters,
    Check,
    // TODO: add your commands here. A variant with fields, like
    // `Check { name: String, town: String }`, takes arguments:
    // `workshop check Maya Leeds`.
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let server = cli.server.clone();

    if let Err(error) = run(cli).await {
        //eprintln!("Error: {error}");
        println!("Error: {error}");

        // The most likely problem: the server isn't running.
        if let Some(error) = error.downcast_ref::<reqwest::Error>() {
            if error.is_connect() {
                eprintln!("Couldn't reach the Workshop at {server}. Is the server running?");
            }
        }

        std::process::exit(1);
    }
}

/// Run one command. Any error goes back to `main`, which prints it.
///
/// `Box<dyn std::error::Error>` means "any kind of error" (Day 9's `dyn`,
/// and Day 7's `Error` trait), so `?` works on reqwest's errors and on
/// `Url`'s errors alike.
async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let server = Url::parse(&cli.server)?;

    match cli.command {
        Command::Check => {
            let res: String = client
                .get(server.join("check")?)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            println!("{res}");
        }

        Command::Letters => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let letters: Vec<Letter> = client
                .get(server.join("letters")?)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            for letter in letters {
                let wish = letter.wish.as_deref().unwrap_or("didn't say");
                println!(
                    "{}, {}, from {}: {wish}",
                    letter.name, letter.age, letter.town
                );
            }
        }
    }

    Ok(())
}
