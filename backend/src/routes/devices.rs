use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;

use crate::error::AppError;
use crate::models::Device;
use crate::uid;

#[derive(Deserialize)]
pub struct RegisterDevice {
    pub uid: String,
    pub account_id: String,
    pub label: Option<String>,
    pub amount_tambala: Option<i64>,
}

pub async fn register(
    db: web::Data<PgPool>,
    body: web::Json<RegisterDevice>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&body.uid)?;

    let account_count: i64 =
        sqlx::query_scalar("SELECT COUNT(1) FROM accounts WHERE id = $1")
            .bind(&body.account_id)
            .fetch_one(db.get_ref())
            .await?;

    if account_count == 0 {
        return Err(AppError::Unprocessable("account not found".into()));
    }

    if let Some(amt) = body.amount_tambala {
        if amt <= 0 {
            return Err(AppError::Unprocessable("amount_tambala must be > 0".into()));
        }
    }

    sqlx::query(
        "INSERT INTO devices (uid, account_id, label, amount_tambala) VALUES ($1, $2, $3, $4)",
    )
    .bind(&uid)
    .bind(&body.account_id)
    .bind(&body.label)
    .bind(body.amount_tambala)
    .execute(db.get_ref())
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().map_or(false, |c| c == "23505") => {
            AppError::Unprocessable("device uid already registered".into())
        }
        _ => AppError::Db(e),
    })?;

    let device = sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1")
        .bind(&uid)
        .fetch_one(db.get_ref())
        .await?;

    tracing::info!(uid = %uid, account_id = %body.account_id, "device registered");

    Ok(HttpResponse::Created().json(device))
}

pub async fn get(
    db: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&path.into_inner())?;
    let device = sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1")
        .bind(&uid)
        .fetch_optional(db.get_ref())
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(HttpResponse::Ok().json(device))
}

pub async fn deregister(
    db: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&path.into_inner())?;
    let affected = sqlx::query("DELETE FROM devices WHERE uid = $1")
        .bind(&uid)
        .execute(db.get_ref())
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound);
    }

    tracing::info!(uid = %uid, "device deregistered");
    Ok(HttpResponse::NoContent().finish())
}
