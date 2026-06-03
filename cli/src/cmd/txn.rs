use clap::Subcommand;
use crate::client::{Client, Transaction};
use crate::fmt;

#[derive(Subcommand)]
pub enum TxnCmd {
    /// List recent transactions
    List {
        /// Max results (1-200)
        #[arg(long, default_value_t = 20)]
        limit: i64,
        /// Filter by bracelet UID
        #[arg(long)]
        device: Option<String>,
        /// Filter by account ID
        #[arg(long)]
        account: Option<String>,
    },
    /// Show a single transaction
    Show {
        /// Transaction ID
        id: String,
    },
}

pub async fn run(client: &Client, cmd: TxnCmd) -> Result<(), String> {
    match cmd {
        TxnCmd::List { limit, device, account } => {
            let mut qs = format!("?limit={limit}");
            if let Some(ref d) = device  { qs.push_str(&format!("&device_uid={d}")); }
            if let Some(ref a) = account { qs.push_str(&format!("&account_id={a}")); }

            let rows: Vec<Transaction> =
                client.get(&format!("/api/transactions{qs}")).await?;

            if rows.is_empty() {
                println!("no transactions found");
                return Ok(());
            }

            // Header
            println!(
                "{:<38}  {:<12}  {:>14}  {:<12}  {}",
                "ID", "Device", "Amount", "Status", "Date"
            );
            println!("{}", "-".repeat(95));

            for t in &rows {
                println!(
                    "{:<38}  {:<12}  {:>14}  {:<12}  {}",
                    t.id,
                    &t.device_uid[..t.device_uid.len().min(12)],
                    fmt::mwk(t.amount_tambala),
                    t.status,
                    fmt::ts(&t.created_at),
                );
            }
        }

        TxnCmd::Show { id } => {
            let t: Transaction =
                client.get(&format!("/api/transactions/{id}")).await?;
            print_txn(&t);
        }
    }
    Ok(())
}

fn print_txn(t: &Transaction) {
    println!("ID:         {}", t.id);
    println!("Device:     {}", t.device_uid);
    println!("Account:    {}", t.account_id);
    println!("Provider:   {}", fmt::provider(&t.provider));
    println!("Amount:     {}", fmt::mwk(t.amount_tambala));
    println!("Status:     {}", fmt::status(&t.status));
    if let Some(ref ext) = t.txn_id_ext {
        println!("Provider ID: {ext}");
    }
    println!("Created:    {}", fmt::ts(&t.created_at));
    println!("Updated:    {}", fmt::ts(&t.updated_at));
}
