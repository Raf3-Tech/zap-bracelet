use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::error::AppError;

#[derive(Deserialize)]
pub struct CreateReader {
    pub device_id: String,
    pub device_secret: String,
}

pub async fn create(
    db:   web::Data<PgPool>,
    body: web::Json<CreateReader>,
) -> Result<HttpResponse, AppError> {
    let secret_hash = {
        let mut h = Sha256::new();
        h.update(body.device_secret.as_bytes());
        format!("{:x}", h.finalize())
    };

    sqlx::query(
        "INSERT INTO readers (device_id, secret_hash) VALUES ($1, $2)
         ON CONFLICT (device_id) DO UPDATE SET secret_hash = EXCLUDED.secret_hash",
    )
    .bind(&body.device_id)
    .bind(&secret_hash)
    .execute(db.get_ref())
    .await?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "device_id":   body.device_id,
        "secret_hash": secret_hash,
    })))
}
