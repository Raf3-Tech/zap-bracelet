use clap::Subcommand;
use serde::Serialize;
use crate::client::{Account, Client};
use crate::fmt;

#[derive(Subcommand)]
pub enum AccountCmd {
    /// Create a new account and link it to a mobile money number
    Create {
        /// Mobile phone number (e.g. +265888123456)
        #[arg(long)]
        phone: String,
        /// Payment provider: airtel or mpamba
        #[arg(long, value_parser = ["airtel", "mpamba"])]
        provider: String,
    },
    /// Show account details
    Show {
        /// Account ID
        id: String,
    },
}

#[derive(Serialize)]
struct CreateBody {
    phone:    String,
    provider: String,
}

pub async fn run(client: &Client, cmd: AccountCmd) -> Result<(), String> {
    match cmd {
        AccountCmd::Create { phone, provider } => {
            let acc: Account = client
                .post("/api/accounts", &CreateBody { phone, provider })
                .await?;
            print_account(&acc);
        }
        AccountCmd::Show { id } => {
            let acc: Account = client.get(&format!("/api/accounts/{id}")).await?;
            print_account(&acc);
        }
    }
    Ok(())
}

fn print_account(a: &Account) {
    println!("ID:       {}", a.id);
    println!("Phone:    {}", a.phone);
    println!("Provider: {}", fmt::provider(&a.provider));
    println!("Since:    {}", fmt::ts(&a.created_at));
}
