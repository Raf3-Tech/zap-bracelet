use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::adapters::{AdapterError, PaymentAdapter, PaymentRequest, PaymentResult, Provider, TxnStatus};

pub struct SidecarUrl(pub String);

// Wire shapes — snake_case matches sidecar server and Rust serde defaults.
#[derive(Serialize)]
struct InitiateBody<'a> {
    provider:       &'a str,
    amount_tambala: u64,
    phone_number:   &'a str,
    reference:      &'a str,
}

#[derive(Deserialize)]
struct InitiateResponse {
    txn_id:         String,
    status:         TxnStatus,
    amount_tambala: u64,
}

#[derive(Serialize)]
struct StatusBody<'a> {
    provider: &'a str,
    txn_id:   &'a str,
}

#[derive(Deserialize)]
struct StatusResponse {
    status: TxnStatus,
}

pub struct SidecarAdapter {
    provider:    Provider,
    sidecar_url: String,
    client:      reqwest::Client,
}

impl SidecarAdapter {
    #[allow(dead_code)]
    pub fn new(provider: Provider, sidecar_url: impl Into<String>) -> Self {
        Self {
            provider,
            sidecar_url: sidecar_url.into(),
            client: reqwest::Client::new(),
        }
    }

    pub fn with_client(provider: Provider, sidecar_url: &str, client: reqwest::Client) -> Self {
        Self { provider, sidecar_url: sidecar_url.to_string(), client }
    }
}

#[async_trait]
impl PaymentAdapter for SidecarAdapter {
    async fn initiate(&self, req: &PaymentRequest) -> Result<PaymentResult, AdapterError> {
        let body = InitiateBody {
            provider:       self.provider.as_str(),
            amount_tambala: req.amount_tambala,
            phone_number:   &req.phone_number,
            reference:      &req.reference,
        };
        let res = self
            .client
            .post(format!("{}/payment/initiate", self.sidecar_url))
            .json(&body)
            .send()
            .await
            .map_err(|e| AdapterError::Unreachable(e.to_string()))?;

        if !res.status().is_success() {
            let http_status = res.status();
            let text = res.text().await.unwrap_or_default();
            return if http_status.is_client_error() {
                Err(AdapterError::Rejected(text))
            } else {
                Err(AdapterError::Unreachable(text))
            };
        }

        let data: InitiateResponse = res
            .json()
            .await
            .map_err(|e| AdapterError::Unreachable(e.to_string()))?;

        Ok(PaymentResult {
            txn_id:         data.txn_id,
            status:         data.status,
            provider:       self.provider,
            amount_tambala: data.amount_tambala,
        })
    }

    async fn status(&self, txn_id: &str) -> Result<TxnStatus, AdapterError> {
        let body = StatusBody {
            provider: self.provider.as_str(),
            txn_id,
        };
        let res = self
            .client
            .post(format!("{}/payment/status", self.sidecar_url))
            .json(&body)
            .send()
            .await
            .map_err(|e| AdapterError::Unreachable(e.to_string()))?;

        if !res.status().is_success() {
            let http_status = res.status();
            let text = res.text().await.unwrap_or_default();
            return if http_status.is_client_error() {
                Err(AdapterError::Rejected(text))
            } else {
                Err(AdapterError::Unreachable(text))
            };
        }

        let data: StatusResponse = res
            .json()
            .await
            .map_err(|e| AdapterError::Unreachable(e.to_string()))?;

        Ok(data.status)
    }

    fn provider(&self) -> Provider {
        self.provider
    }
}
