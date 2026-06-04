//! Customer authentication: PIN hashing and a session-token request extractor.
//!
//! Customers authenticate with phone + PIN (see `routes::auth`). A successful
//! login mints an opaque bearer token stored in the `sessions` table. Protected
//! handlers take an [`AuthedAccount`] extractor argument, which validates the
//! `Authorization: Bearer <token>` header against that table.

use actix_web::{dev::Payload, web, FromRequest, HttpRequest};
use futures_util::future::LocalBoxFuture;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::error::AppError;
use crate::models::Account;

/// SHA-256 hex of a PIN — same scheme as `readers.secret_hash`.
pub fn hash_pin(pin: &str) -> String {
    let mut h = Sha256::new();
    h.update(pin.as_bytes());
    format!("{:x}", h.finalize())
}

/// The account behind a valid session token. Use as a handler argument to
/// require (and identify) an authenticated customer.
pub struct AuthedAccount(pub Account);

fn bearer(req: &HttpRequest) -> Option<String> {
    req.headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::to_owned)
}

impl FromRequest for AuthedAccount {
    type Error = actix_web::Error;
    type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let token = bearer(req);
        let pool = req.app_data::<web::Data<PgPool>>().cloned();

        Box::pin(async move {
            let token =
                token.ok_or_else(|| AppError::Unauthorized("missing bearer token".into()))?;
            let pool = pool
                .ok_or_else(|| AppError::Unauthorized("server misconfigured".into()))?;

            let account = sqlx::query_as::<_, Account>(
                "SELECT a.* FROM accounts a
                 JOIN sessions s ON s.account_id = a.id
                 WHERE s.token = $1 AND s.expires_at > NOW()",
            )
            .bind(&token)
            .fetch_optional(pool.get_ref())
            .await
            .map_err(AppError::Db)?
            .ok_or_else(|| AppError::Unauthorized("invalid or expired session".into()))?;

            Ok(AuthedAccount(account))
        })
    }
}
