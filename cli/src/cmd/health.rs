use crate::client::Client;

pub async fn run(client: &Client) -> Result<(), String> {
    let h = client.get::<crate::client::Health>("/health").await?;
    println!("status: {}  db: {}", h.status, h.db);
    Ok(())
}
