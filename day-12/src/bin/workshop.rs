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

use day_12::{Letter, ManifestResponse, Present};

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
    Check {
        town: String,
        name: String,
    },
    Choose {
        town: String,
        name: String,
    },
    Wrap {
        town: String,
        name: String,
    },
    Load,
    Manifest,
    Overview,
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

        Command::Check { town, name } => {
            let mut url = server.join("check")?;

            url.path_segments_mut()
                .expect("url is invalid")
                .push(&town)
                .push(&name);

            let res = client.get(url).send().await?.error_for_status();

            match res {
                Ok(res) => println!("{}", res.json::<String>().await?),
                Err(err) => println!(
                    "{}\nNo child from {} with name {} was found",
                    err, town, name
                ),
            };
        }

        Command::Choose { town, name } => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let mut url = server.join("choose")?;

            url.path_segments_mut()
                .expect("url is invalid")
                .push(&town)
                .push(&name);

            let res: String = client
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            println!("{res}");
        }

        Command::Wrap { town, name } => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let mut url = server.join("wrap")?;

            url.path_segments_mut()
                .expect("url is invalid")
                .push(&town)
                .push(&name);

            let res: String = client
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            println!("{res}");
        }

        Command::Load => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let presents: Vec<Present> = client
                .get(server.join("load")?)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            for (i, p) in presents.iter().enumerate() {
                println!("{} {p}\n", i + 1);
            }
        }

        Command::Manifest => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let manifest: ManifestResponse = client
                .get(server.join("manifest")?)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            for (i, p) in manifest.presents_ok.iter().enumerate() {
                println!("{} {p}\n", i + 1);
            }

            println!("The following presents need checking:");
            for (i, check) in manifest.presents_needs_checking.iter().enumerate() {
                println!("{} {check} \n", i + 1);
            }
        }

        Command::Overview => {
            // Send `GET /letters`, check it worked, and read the JSON that
            // comes back into a `Vec<Letter>`.
            let overview: Vec<String> = client
                .get(server.join("overview")?)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            for (i, p) in overview.iter().enumerate() {
                println!("{} {p}\n", i + 1);
            }
        }
    }

    Ok(())
}
