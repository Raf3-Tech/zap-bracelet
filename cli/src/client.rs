use serde::{de::DeserializeOwned, Deserialize, Serialize};

pub struct Client {
    base: String,
    http: reqwest::Client,
}

impl Client {
    pub fn new(base: String) -> Self {
        let base = base.trim_end_matches('/').to_string();
        Self { base, http: reqwest::Client::new() }
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}{}", self.base, path);
        let res = self.http.get(&url).send().await.map_err(|e| e.to_string())?;
        self.decode(res).await
    }

    pub async fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, String> {
        let url = format!("{}{}", self.base, path);
        let res = self.http.post(&url).json(body).send().await.map_err(|e| e.to_string())?;
        self.decode(res).await
    }

    pub async fn delete(&self, path: &str) -> Result<(), String> {
        let url = format!("{}{}", self.base, path);
        let res = self.http.delete(&url).send().await.map_err(|e| e.to_string())?;
        if res.status().is_success() || res.status().as_u16() == 204 {
            Ok(())
        } else {
            Err(api_error(res).await)
        }
    }

    async fn decode<T: DeserializeOwned>(&self, res: reqwest::Response) -> Result<T, String> {
        if res.status().is_success() {
            res.json::<T>().await.map_err(|e| format!("parse error: {e}"))
        } else {
            Err(api_error(res).await)
        }
    }
}

async fn api_error(res: reqwest::Response) -> String {
    let status = res.status();
    let body = res.text().await.unwrap_or_default();
    // Try to extract {"error": "..."} message
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
        if let Some(msg) = v.get("error").and_then(|e| e.as_str()) {
            return format!("HTTP {status}: {msg}");
        }
    }
    format!("HTTP {status}: {body}")
}

// ── Shared response types ─────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Account {
    pub id: String,
    pub phone: String,
    pub provider: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct Device {
    pub uid: String,
    pub account_id: String,
    pub label: Option<String>,
    pub registered_at: String,
    pub amount_tambala: Option<i64>,
}

#[derive(Deserialize)]
pub struct Transaction {
    pub id: String,
    pub device_uid: String,
    pub account_id: String,
    pub provider: String,
    pub amount_tambala: i64,
    pub status: String,
    pub txn_id_ext: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct ReaderCreated {
    pub device_id: String,
    pub secret_hash: String,
}

#[derive(Deserialize)]
pub struct Health {
    pub status: String,
    pub db: String,
}
