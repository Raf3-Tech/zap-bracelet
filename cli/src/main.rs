mod client;
mod cmd;
mod fmt;

use clap::{Parser, Subcommand};
use client::Client;

/// ZAP — NFC bracelet management CLI
///
/// Set ZAP_API_URL to point at your backend (default: http://localhost:8080).
#[derive(Parser)]
#[command(name = "zap", version, about, long_about = None)]
struct Cli {
    /// Backend API base URL
    #[arg(long, env = "ZAP_API_URL", default_value = "http://localhost:8080")]
    api_url: String,

    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Check backend health
    Health,

    /// Account management
    #[command(subcommand)]
    Account(cmd::account::AccountCmd),

    /// Bracelet (device) management
    #[command(subcommand)]
    Device(cmd::device::DeviceCmd),

    /// Transaction history
    #[command(subcommand, alias = "txn")]
    Transaction(cmd::txn::TxnCmd),

    /// Reader provisioning  [maintainer]
    #[command(subcommand)]
    Reader(cmd::reader::ReaderCmd),
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let client = Client::new(cli.api_url);

    let result = match cli.command {
        Cmd::Health                => cmd::health::run(&client).await,
        Cmd::Account(sub)          => cmd::account::run(&client, sub).await,
        Cmd::Device(sub)           => cmd::device::run(&client, sub).await,
        Cmd::Transaction(sub)      => cmd::txn::run(&client, sub).await,
        Cmd::Reader(sub)           => cmd::reader::run(&client, sub).await,
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
