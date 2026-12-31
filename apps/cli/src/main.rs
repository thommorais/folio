#[macro_use]
mod stream;

mod brief;
mod capture;
mod cli;
mod commands;
mod compact;
mod consent;
mod context;
mod draft;
mod export;
mod failure;
mod integrations;
mod marker;
mod metrics;
mod observation;
mod output;
mod patch;
mod present;
mod runtime;
mod scope;
mod transfer;
mod usage;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    output::set_json(cli.json);
    if let Err(error) = commands::run(cli) {
        let message = failure::message(&error);
        if output::is_json() {
            eprintln!("{}", serde_json::json!({ "error": message }));
        } else {
            eprintln!("folio: {message}");
        }
        std::process::exit(failure::exit_code(&error));
    }
}
