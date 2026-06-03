use clap::Subcommand;
use serde::Serialize;
use crate::client::{Client, ReaderCreated};

#[derive(Subcommand)]
pub enum ReaderCmd {
    /// Provision (register or rotate secret for) a NFC reader  [maintainer]
    ///
    /// The device-id should be the ATECC608A serial printed to the defmt
    /// log on first boot (18 hex chars).  Use any strong random string as
    /// the secret; it is SHA-256 hashed before storage.
    Provision {
        /// Reader device ID (ATECC608A serial in hex, or any unique string)
        #[arg(long)]
        id: String,
        /// Pre-shared secret (will be SHA-256 hashed; never stored in plain text)
        #[arg(long)]
        secret: String,
    },
}

#[derive(Serialize)]
struct ProvisionBody {
    device_id:     String,
    device_secret: String,
}

pub async fn run(client: &Client, cmd: ReaderCmd) -> Result<(), String> {
    match cmd {
        ReaderCmd::Provision { id, secret } => {
            let r: ReaderCreated = client
                .post("/api/readers", &ProvisionBody {
                    device_id:     id,
                    device_secret: secret,
                })
                .await?;
            println!("provisioned reader");
            println!("Device ID:   {}", r.device_id);
            println!("Secret hash: {}", r.secret_hash);
            println!();
            println!("Set DEVICE_SECRET in firmware/.cargo/config.toml and reflash.");
        }
    }
    Ok(())
}
