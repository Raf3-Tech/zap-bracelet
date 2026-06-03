use clap::Subcommand;
use serde::Serialize;
use crate::client::{Client, Device};
use crate::fmt;

#[derive(Subcommand)]
pub enum DeviceCmd {
    /// Register a bracelet UID to an account
    Register {
        /// NFC UID in hex (8, 14, or 20 chars)
        #[arg(long)]
        uid: String,
        /// Account ID to link
        #[arg(long)]
        account: String,
        /// Human-readable label (optional)
        #[arg(long)]
        label: Option<String>,
        /// Default payment amount in tambala (100 tambala = MWK 1.00)
        #[arg(long)]
        amount: Option<i64>,
    },
    /// Show bracelet details
    Show {
        /// NFC UID in hex
        uid: String,
    },
    /// Update the default payment amount for a bracelet
    SetAmount {
        /// NFC UID in hex
        uid: String,
        /// New amount in tambala
        amount: i64,
    },
    /// Deregister (unlink) a bracelet
    Remove {
        /// NFC UID in hex
        uid: String,
    },
}

#[derive(Serialize)]
struct RegisterBody {
    uid:             String,
    account_id:      String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label:           Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount_tambala:  Option<i64>,
}

#[derive(Serialize)]
struct SetAmountBody {
    uid:            String,
    account_id:     String,
    amount_tambala: i64,
}

pub async fn run(client: &Client, cmd: DeviceCmd) -> Result<(), String> {
    match cmd {
        DeviceCmd::Register { uid, account, label, amount } => {
            let dev: Device = client
                .post("/api/devices", &RegisterBody {
                    uid,
                    account_id: account,
                    label,
                    amount_tambala: amount,
                })
                .await?;
            print_device(&dev);
        }
        DeviceCmd::Show { uid } => {
            let dev: Device = client.get(&format!("/api/devices/{uid}")).await?;
            print_device(&dev);
        }
        DeviceCmd::SetAmount { uid, amount } => {
            // Read current device to get account_id, then re-register with new amount.
            // The backend uses INSERT … ON CONFLICT to handle idempotent re-registration.
            let current: Device = client.get(&format!("/api/devices/{uid}")).await?;
            let dev: Device = client
                .post("/api/devices", &RegisterBody {
                    uid: uid.clone(),
                    account_id: current.account_id,
                    label: current.label,
                    amount_tambala: Some(amount),
                })
                .await
                .map_err(|e| {
                    // If already registered the endpoint returns 422; use PATCH pattern instead.
                    // For now surface the error so the user knows to deregister first.
                    format!("{e}\nhint: deregister first with: zap device remove {uid}")
                })?;
            print_device(&dev);
        }
        DeviceCmd::Remove { uid } => {
            client.delete(&format!("/api/devices/{uid}")).await?;
            println!("deregistered {uid}");
        }
    }
    Ok(())
}

fn print_device(d: &Device) {
    println!("UID:       {}", d.uid);
    println!("Account:   {}", d.account_id);
    if let Some(ref lbl) = d.label {
        println!("Label:     {lbl}");
    }
    match d.amount_tambala {
        Some(a) => println!("Amount:    {}", fmt::mwk(a)),
        None    => println!("Amount:    (not set)"),
    }
    println!("Since:     {}", fmt::ts(&d.registered_at));
}
