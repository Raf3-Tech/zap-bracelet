use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Account {
    pub id: String,
    pub phone: String,
    pub provider: String,
    pub created_at: DateTime<Utc>,
    /// SHA-256 hex of the customer PIN. Never serialized to clients.
    #[serde(skip_serializing)]
    pub pin_hash: Option<String>,
    /// Max successful+pending spend per day, in tambala. NULL = no cap.
    pub daily_limit_tambala: Option<i64>,
    /// Taps above this amount (tambala) require the PIN. NULL = never.
    pub pin_threshold_tambala: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Device {
    pub uid: String,
    pub account_id: String,
    pub label: Option<String>,
    pub registered_at: DateTime<Utc>,
    pub amount_tambala: Option<i64>,
    /// A frozen bracelet (lost/stolen) rejects all taps.
    pub frozen: bool,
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
