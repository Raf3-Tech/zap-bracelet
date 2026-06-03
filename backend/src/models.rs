use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Account {
    pub id: String,
    pub phone: String,
    pub provider: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Device {
    pub uid: String,
    pub account_id: String,
    pub label: Option<String>,
    pub registered_at: DateTime<Utc>,
    pub amount_tambala: Option<i64>,
}

/// All monetary values in tambala (1 MWK = 100 tambala). No floats.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    pub id: String,
    pub device_uid: String,
    pub account_id: String,
    pub provider: String,
    pub amount_tambala: i64,
    pub status: String,
    pub txn_id_ext: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
