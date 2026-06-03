use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::Account;

#[derive(Deserialize)]
pub struct CreateAccount {
    pub phone: String,
    pub provider: String,
}

pub async fn create(
    db: web::Data<PgPool>,
    body: web::Json<CreateAccount>,
) -> Result<HttpResponse, AppError> {
    let phone = body.phone.trim().to_string();
    if phone.is_empty() {
        return Err(AppError::Unprocessable("phone is required".into()));
    }
    if !matches!(body.provider.as_str(), "airtel" | "mpamba") {
        return Err(AppError::Unprocessable(
            "provider must be 'airtel' or 'mpamba'".into(),
        ));
    }

    let id = Uuid::new_v4().to_string();

    sqlx::query("INSERT INTO accounts (id, phone, provider) VALUES ($1, $2, $3)")
        .bind(&id)
        .bind(&phone)
        .bind(&body.provider)
        .execute(db.get_ref())
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err) if db_err.code().map_or(false, |c| c == "23505") => {
                AppError::Unprocessable("phone already registered".into())
            }
            _ => AppError::Db(e),
        })?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&id)
        .fetch_one(db.get_ref())
        .await?;

    Ok(HttpResponse::Created().json(account))
}

pub async fn get(
    db: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&id)
        .fetch_optional(db.get_ref())
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(HttpResponse::Ok().json(account))
}
