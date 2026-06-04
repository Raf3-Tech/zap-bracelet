//! Customer self-service endpoints — all scoped to the authenticated account
//! via the [`AuthedAccount`] extractor, so a customer can only ever see and
//! mutate their own profile, bracelets, and transactions.

use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;

use crate::customer_auth::{hash_pin, AuthedAccount};
use crate::error::AppError;
use crate::models::{Account, Device, Transaction};
use crate::sidecar_adapter::SidecarUrl;
use crate::uid;

fn validate_pin(pin: &str) -> Result<(), AppError> {
    if pin.len() < 4 || pin.len() > 12 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::Unprocessable("pin must be 4–12 digits".into()));
    }
    Ok(())
}

fn check_amount(amount: Option<i64>) -> Result<(), AppError> {
    if let Some(a) = amount {
        if a <= 0 {
            return Err(AppError::Unprocessable("amount_tambala must be > 0".into()));
        }
    }
    Ok(())
}

// ── Profile ────────────────────────────────────────────────────────────────

/// GET /api/me — the current account.
pub async fn get_me(me: AuthedAccount) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(me.0))
}

#[derive(Deserialize)]
pub struct UpdateMe {
    pub phone: Option<String>,
    pub provider: Option<String>,
}

/// PATCH /api/me — update phone and/or mobile-money provider.
pub async fn update_me(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    body: web::Json<UpdateMe>,
) -> Result<HttpResponse, AppError> {
    if let Some(p) = &body.provider {
        if !matches!(p.as_str(), "airtel" | "mpamba") {
            return Err(AppError::Unprocessable(
                "provider must be 'airtel' or 'mpamba'".into(),
            ));
        }
    }
    let phone = body.phone.as_ref().map(|p| p.trim().to_string());
    if let Some(p) = &phone {
        if p.is_empty() {
            return Err(AppError::Unprocessable("phone cannot be empty".into()));
        }
    }

    sqlx::query(
        "UPDATE accounts
         SET phone = COALESCE($1, phone), provider = COALESCE($2, provider)
         WHERE id = $3",
    )
    .bind(phone.as_deref())
    .bind(body.provider.as_deref())
    .bind(&me.0.id)
    .execute(db.get_ref())
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(d) if d.code().map_or(false, |c| c == "23505") => {
            AppError::Unprocessable("phone already registered".into())
        }
        _ => AppError::Db(e),
    })?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&me.0.id)
        .fetch_one(db.get_ref())
        .await?;
    Ok(HttpResponse::Ok().json(account))
}

#[derive(Deserialize)]
pub struct UpdateLimits {
    /// NULL clears the cap; otherwise daily max spend in tambala.
    pub daily_limit_tambala: Option<i64>,
    /// NULL clears; otherwise taps above this require the PIN.
    pub pin_threshold_tambala: Option<i64>,
}

/// PATCH /api/me/limits — set spending controls. Both fields are replaced
/// wholesale (omit/null = cleared), so the UI always sends the desired state.
pub async fn update_limits(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    body: web::Json<UpdateLimits>,
) -> Result<HttpResponse, AppError> {
    for v in [body.daily_limit_tambala, body.pin_threshold_tambala] {
        if let Some(v) = v {
            if v < 0 {
                return Err(AppError::Unprocessable("limits must be >= 0".into()));
            }
        }
    }

    sqlx::query("UPDATE accounts SET daily_limit_tambala = $1, pin_threshold_tambala = $2 WHERE id = $3")
        .bind(body.daily_limit_tambala)
        .bind(body.pin_threshold_tambala)
        .bind(&me.0.id)
        .execute(db.get_ref())
        .await?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&me.0.id)
        .fetch_one(db.get_ref())
        .await?;
    Ok(HttpResponse::Ok().json(account))
}

#[derive(Deserialize)]
pub struct ChangePin {
    pub current_pin: String,
    pub new_pin: String,
}

/// POST /api/me/pin — change the PIN (verifying the current one first).
pub async fn change_pin(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    body: web::Json<ChangePin>,
) -> Result<HttpResponse, AppError> {
    let current_ok = me
        .0
        .pin_hash
        .as_deref()
        .map_or(false, |h| h == hash_pin(&body.current_pin));
    if !current_ok {
        return Err(AppError::Unauthorized("current PIN is incorrect".into()));
    }
    validate_pin(&body.new_pin)?;

    sqlx::query("UPDATE accounts SET pin_hash = $1 WHERE id = $2")
        .bind(hash_pin(&body.new_pin))
        .bind(&me.0.id)
        .execute(db.get_ref())
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

// ── Bracelets ────────────────────────────────────────────────────────────────

/// GET /api/me/devices — bracelets owned by this account.
pub async fn list_devices(
    db: web::Data<PgPool>,
    me: AuthedAccount,
) -> Result<HttpResponse, AppError> {
    let devices = sqlx::query_as::<_, Device>(
        "SELECT * FROM devices WHERE account_id = $1 ORDER BY registered_at DESC",
    )
    .bind(&me.0.id)
    .fetch_all(db.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(devices))
}

#[derive(Deserialize)]
pub struct ClaimDevice {
    pub uid: String,
    pub label: Option<String>,
    pub amount_tambala: Option<i64>,
}

/// POST /api/me/devices — claim/register a bracelet to this account.
pub async fn claim_device(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    body: web::Json<ClaimDevice>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&body.uid)?;
    check_amount(body.amount_tambala)?;

    sqlx::query(
        "INSERT INTO devices (uid, account_id, label, amount_tambala) VALUES ($1, $2, $3, $4)",
    )
    .bind(&uid)
    .bind(&me.0.id)
    .bind(&body.label)
    .bind(body.amount_tambala)
    .execute(db.get_ref())
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(d) if d.code().map_or(false, |c| c == "23505") => {
            AppError::Unprocessable("device uid already registered".into())
        }
        _ => AppError::Db(e),
    })?;

    let device = sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1")
        .bind(&uid)
        .fetch_one(db.get_ref())
        .await?;
    tracing::info!(uid = %uid, account_id = %me.0.id, "bracelet claimed");
    Ok(HttpResponse::Created().json(device))
}

#[derive(Deserialize)]
pub struct UpdateDevice {
    pub label: Option<String>,
    pub amount_tambala: Option<i64>,
    /// Freeze (lost/stolen) or unfreeze the bracelet.
    pub frozen: Option<bool>,
}

/// Fetch a device only if it belongs to this account, else 404.
async fn owned_device(pool: &PgPool, uid: &str, account_id: &str) -> Result<Device, AppError> {
    sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1 AND account_id = $2")
        .bind(uid)
        .bind(account_id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)
}

/// PATCH /api/me/devices/{uid} — rename, set tap amount, freeze/unfreeze.
pub async fn update_device(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    path: web::Path<String>,
    body: web::Json<UpdateDevice>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&path.into_inner())?;
    owned_device(db.get_ref(), &uid, &me.0.id).await?;
    check_amount(body.amount_tambala)?;

    sqlx::query(
        "UPDATE devices
         SET label = COALESCE($1, label),
             amount_tambala = COALESCE($2, amount_tambala),
             frozen = COALESCE($3, frozen)
         WHERE uid = $4 AND account_id = $5",
    )
    .bind(body.label.as_deref())
    .bind(body.amount_tambala)
    .bind(body.frozen)
    .bind(&uid)
    .bind(&me.0.id)
    .execute(db.get_ref())
    .await?;

    let device = sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1")
        .bind(&uid)
        .fetch_one(db.get_ref())
        .await?;
    Ok(HttpResponse::Ok().json(device))
}

/// DELETE /api/me/devices/{uid} — deregister one of this account's bracelets.
pub async fn deregister_device(
    db: web::Data<PgPool>,
    me: AuthedAccount,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&path.into_inner())?;
    let affected = sqlx::query("DELETE FROM devices WHERE uid = $1 AND account_id = $2")
        .bind(&uid)
        .bind(&me.0.id)
        .execute(db.get_ref())
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(HttpResponse::NoContent().finish())
}

// ── Transactions ─────────────────────────────────────────────────────────────

/// GET /api/me/transactions — this account's recent transactions.
pub async fn list_transactions(
    db: web::Data<PgPool>,
    me: AuthedAccount,
) -> Result<HttpResponse, AppError> {
    let txns = sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transactions WHERE account_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(&me.0.id)
    .fetch_all(db.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(txns))
}

// ── WiFi (Afrimax) ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct WifiReq {
    pub device_mac: String,
    pub duration_minutes: i64,
}

#[derive(serde::Serialize)]
struct WifiSessionBody<'a> {
    device_mac: &'a str,
    duration_minutes: i64,
}

#[derive(serde::Deserialize)]
struct WifiSessionResp {
    token: String,
    expires_at: String,
}

/// POST /api/me/wifi — buy/extend an Afrimax WiFi session via the sidecar.
pub async fn buy_wifi(
    http: web::Data<reqwest::Client>,
    sidecar: web::Data<SidecarUrl>,
    _me: AuthedAccount,
    body: web::Json<WifiReq>,
) -> Result<HttpResponse, AppError> {
    if body.device_mac.trim().is_empty() {
        return Err(AppError::Unprocessable("device_mac is required".into()));
    }
    if body.duration_minutes <= 0 {
        return Err(AppError::Unprocessable(
            "duration_minutes must be > 0".into(),
        ));
    }

    let res = http
        .post(format!("{}/wifi/session", sidecar.0))
        .json(&WifiSessionBody {
            device_mac: body.device_mac.trim(),
            duration_minutes: body.duration_minutes,
        })
        .send()
        .await
        .map_err(|e| AppError::Forbidden(format!("wifi sidecar unreachable: {e}")))?;

    if !res.status().is_success() {
        let text = res.text().await.unwrap_or_default();
        return Err(AppError::Unprocessable(format!(
            "wifi session failed: {text}"
        )));
    }

    let data: WifiSessionResp = res
        .json()
        .await
        .map_err(|e| AppError::Unprocessable(format!("bad wifi response: {e}")))?;

    Ok(HttpResponse::Ok().json(json!({
        "token": data.token,
        "expires_at": data.expires_at,
    })))
}
