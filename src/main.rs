mod cli;
mod client;

use clap::Parser;
use cli::Args;

fn main() {
    let args = Args::parse();

    match client::run(args) {
        Ok(()) => println!("Done."),
        Err(err) => eprintln!("Error: {}", err),
    };
}
