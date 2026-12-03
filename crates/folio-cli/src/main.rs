mod cli;
mod commands;
mod output;
mod present;
mod runtime;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    output::set_json(cli.json);
    if let Err(error) = commands::run(cli) {
        if output::is_json() {
            eprintln!("{}", serde_json::json!({ "error": error.to_string() }));
        } else {
            eprintln!("folio: {error}");
        }
        std::process::exit(1);
    }
}
