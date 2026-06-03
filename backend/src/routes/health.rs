use actix_web::{web, HttpResponse};
use serde_json::json;
use sqlx::PgPool;

pub async fn health(db: web::Data<PgPool>) -> HttpResponse {
    let db_ok = sqlx::query("SELECT 1")
        .execute(db.get_ref())
        .await
        .is_ok();

    if db_ok {
        HttpResponse::Ok().json(json!({ "status": "ok", "db": "ok" }))
    } else {
        HttpResponse::ServiceUnavailable()
            .json(json!({ "status": "degraded", "db": "unreachable" }))
    }
}
