use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::customer_auth::{hash_pin, AuthedAccount};
use crate::error::AppError;
use crate::models::Account;

fn validate_pin(pin: &str) -> Result<(), AppError> {
    if pin.len() < 4 || pin.len() > 12 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::Unprocessable("pin must be 4–12 digits".into()));
    }
    Ok(())
}

fn validate_provider(p: &str) -> Result<(), AppError> {
    if matches!(p, "airtel" | "mpamba") {
        Ok(())
    } else {
        Err(AppError::Unprocessable(
            "provider must be 'airtel' or 'mpamba'".into(),
        ))
    }
}

/// Mint a 30-day session bearer token for an account.
async fn new_session(pool: &PgPool, account_id: &str) -> Result<String, AppError> {
    let token = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sessions (token, account_id, expires_at)
         VALUES ($1, $2, NOW() + INTERVAL '30 days')",
    )
    .bind(&token)
    .bind(account_id)
    .execute(pool)
    .await?;
    Ok(token)
}

#[derive(Deserialize)]
pub struct SignupReq {
    pub phone: String,
    pub provider: String,
    pub pin: String,
}

/// POST /api/auth/signup — create an account with a PIN and return a session.
pub async fn signup(
    db: web::Data<PgPool>,
    body: web::Json<SignupReq>,
) -> Result<HttpResponse, AppError> {
    let phone = body.phone.trim().to_string();
    if phone.is_empty() {
        return Err(AppError::Unprocessable("phone is required".into()));
    }
    validate_provider(&body.provider)?;
    validate_pin(&body.pin)?;

    let id = Uuid::new_v4().to_string();
    let pin_hash = hash_pin(&body.pin);

    sqlx::query("INSERT INTO accounts (id, phone, provider, pin_hash) VALUES ($1, $2, $3, $4)")
        .bind(&id)
        .bind(&phone)
        .bind(&body.provider)
        .bind(&pin_hash)
        .execute(db.get_ref())
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(d) if d.code().map_or(false, |c| c == "23505") => {
                AppError::Unprocessable("phone already registered".into())
            }
            _ => AppError::Db(e),
        })?;

    let token = new_session(db.get_ref(), &id).await?;
    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&id)
        .fetch_one(db.get_ref())
        .await?;

    tracing::info!(account_id = %id, "customer signed up");
    Ok(HttpResponse::Created().json(json!({ "token": token, "account": account })))
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub phone: String,
    pub pin: String,
}

/// POST /api/auth/login — verify phone + PIN and return a session.
pub async fn login(
    db: web::Data<PgPool>,
    body: web::Json<LoginReq>,
) -> Result<HttpResponse, AppError> {
    let phone = body.phone.trim();

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE phone = $1")
        .bind(phone)
        .fetch_optional(db.get_ref())
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid phone or PIN".into()))?;

    let ok = account
        .pin_hash
        .as_deref()
        .map_or(false, |h| h == hash_pin(&body.pin));
    if !ok {
        return Err(AppError::Unauthorized("invalid phone or PIN".into()));
    }

    let token = new_session(db.get_ref(), &account.id).await?;
    tracing::info!(account_id = %account.id, "customer logged in");
    Ok(HttpResponse::Ok().json(json!({ "token": token, "account": account })))
}

/// POST /api/auth/logout — invalidate the presented session token.
pub async fn logout(
    db: web::Data<PgPool>,
    req: HttpRequest,
    _me: AuthedAccount,
) -> Result<HttpResponse, AppError> {
    if let Some(tok) = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(tok)
            .execute(db.get_ref())
            .await?;
    }
    Ok(HttpResponse::NoContent().finish())
}
