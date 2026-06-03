// Scaffolded for Phase 5 — implementations added when payment routing is wired in.
#![allow(dead_code)]

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Airtel,
    Mpamba,
}

impl Provider {
    pub fn as_str(self) -> &'static str {
        match self {
            Provider::Airtel => "airtel",
            Provider::Mpamba => "mpamba",
        }
    }
}

impl std::str::FromStr for Provider {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "airtel" => Ok(Provider::Airtel),
            "mpamba" => Ok(Provider::Mpamba),
            other => Err(format!("unknown provider: {other}")),
        }
    }
}

/// All amounts in tambala (1 MWK = 100 tambala). No floats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequest {
    pub provider: Provider,
    pub amount_tambala: u64,
    pub phone_number: String,
    pub reference: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentResult {
    pub txn_id: String,
    pub status: TxnStatus,
    pub provider: Provider,
    pub amount_tambala: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TxnStatus {
    Pending,
    Success,
    Failed,
    Cancelled,
}

impl std::fmt::Display for TxnStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending   => f.write_str("pending"),
            Self::Success   => f.write_str("success"),
            Self::Failed    => f.write_str("failed"),
            Self::Cancelled => f.write_str("cancelled"),
        }
    }
}

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("provider rejected: {0}")]
    Rejected(String),
    #[error("provider unreachable: {0}")]
    Unreachable(String),
    #[error("timeout")]
    Timeout,
}

#[async_trait]
pub trait PaymentAdapter: Send + Sync {
    async fn initiate(&self, req: &PaymentRequest) -> Result<PaymentResult, AdapterError>;
    async fn status(&self, txn_id: &str) -> Result<TxnStatus, AdapterError>;
    fn provider(&self) -> Provider;
}
