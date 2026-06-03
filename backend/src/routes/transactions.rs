use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;

use crate::error::AppError;
use crate::models::Transaction;

#[derive(Deserialize)]
pub struct ListParams {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
    pub device_uid: Option<String>,
    pub account_id: Option<String>,
}

fn default_limit() -> i64 {
    50
}

pub async fn list(
    db: web::Data<PgPool>,
    params: web::Query<ListParams>,
) -> Result<HttpResponse, AppError> {
    let limit = params.limit.clamp(1, 200);
    let offset = params.offset.max(0);

    let rows: Vec<Transaction> = match (&params.device_uid, &params.account_id) {
        (Some(uid), _) => {
            sqlx::query_as::<_, Transaction>(
                "SELECT * FROM transactions WHERE device_uid = $1
                 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(uid)
            .bind(limit)
            .bind(offset)
            .fetch_all(db.get_ref())
            .await?
        }
        (_, Some(aid)) => {
            sqlx::query_as::<_, Transaction>(
                "SELECT * FROM transactions WHERE account_id = $1
                 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(aid)
            .bind(limit)
            .bind(offset)
            .fetch_all(db.get_ref())
            .await?
        }
        _ => {
            sqlx::query_as::<_, Transaction>(
                "SELECT * FROM transactions ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(db.get_ref())
            .await?
        }
    };

    Ok(HttpResponse::Ok().json(rows))
}

pub async fn get(
    db: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    let txn = sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transactions WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(db.get_ref())
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(HttpResponse::Ok().json(txn))
}
