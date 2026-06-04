use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::adapters::{PaymentAdapter, PaymentRequest, Provider};
use crate::error::AppError;
use crate::models::{Account, Device, Transaction};
use crate::sidecar_adapter::{SidecarAdapter, SidecarUrl};
use crate::uid;

#[derive(Deserialize)]
pub struct TapRequest {
    pub uid: String,
    /// Optional PIN, required only when the tap amount exceeds the account's
    /// `pin_threshold_tambala`.
    #[serde(default)]
    pub pin: Option<String>,
}

/// POST /tap — called on every NFC card read.
///
/// Idempotent within a 30-second window: a second tap on the same device
/// within 30 s returns the existing pending transaction without calling the
/// payment provider again.
pub async fn tap(
    db:      web::Data<PgPool>,
    http:    web::Data<reqwest::Client>,
    sidecar: web::Data<SidecarUrl>,
    body:    web::Json<TapRequest>,
) -> Result<HttpResponse, AppError> {
    let uid = uid::validate(&body.uid)?;

    // Look up device — must be registered and have a payment amount configured.
    let device = sqlx::query_as::<_, Device>("SELECT * FROM devices WHERE uid = $1")
        .bind(&uid)
        .fetch_optional(db.get_ref())
        .await?
        .ok_or(AppError::NotFound)?;

    let amount_tambala = device
        .amount_tambala
        .ok_or_else(|| AppError::Unprocessable("device not configured for payment".into()))?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1")
        .bind(&device.account_id)
        .fetch_one(db.get_ref())
        .await?;

    let provider = account
        .provider
        .parse::<Provider>()
        .map_err(AppError::Unprocessable)?;

    // ── Money-safety guards ────────────────────────────────────────────────
    // 1. Frozen (lost/stolen) bracelets never pay.
    if device.frozen {
        return Err(AppError::Forbidden("device is frozen".into()));
    }

    // 2. PIN required for taps above the account threshold.
    if let Some(threshold) = account.pin_threshold_tambala {
        if amount_tambala > threshold {
            let provided = body
                .pin
                .as_deref()
                .ok_or_else(|| AppError::Unauthorized("PIN required for this amount".into()))?;
            let ok = account
                .pin_hash
                .as_deref()
                .map_or(false, |h| h == crate::customer_auth::hash_pin(provided));
            if !ok {
                return Err(AppError::Unauthorized("invalid PIN".into()));
            }
        }
    }

    // 3. Daily spending cap (counts today's pending + successful spend).
    if let Some(limit) = account.daily_limit_tambala {
        // SUM(bigint) is NUMERIC in Postgres — cast back to BIGINT for i64 decode.
        let spent: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount_tambala), 0)::BIGINT FROM transactions
             WHERE account_id = $1 AND status IN ('pending', 'success')
               AND created_at >= date_trunc('day', NOW())",
        )
        .bind(&account.id)
        .fetch_one(db.get_ref())
        .await?;
        if spent + amount_tambala > limit {
            return Err(AppError::Unprocessable(
                "daily spending limit exceeded".into(),
            ));
        }
    }

    // Idempotency: return existing pending transaction if one was created in
    // the last 30 seconds for this device.
    let existing = sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transactions
         WHERE device_uid = $1 AND status = 'pending'
           AND created_at > NOW() - INTERVAL '30 seconds'
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&uid)
    .fetch_optional(db.get_ref())
    .await?;

    if let Some(txn) = existing {
        tracing::info!(uid = %uid, txn_id = %txn.id, "tap deduplicated");
        return Ok(HttpResponse::Accepted().json(txn));
    }

    // Insert a pending transaction before calling the provider so a crash
    // after the call but before the update leaves a visible record.
    let txn_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO transactions
             (id, device_uid, account_id, provider, amount_tambala, status)
         VALUES ($1, $2, $3, $4, $5, 'pending')",
    )
    .bind(&txn_id)
    .bind(&uid)
    .bind(&account.id)
    .bind(provider.as_str())
    .bind(amount_tambala)
    .execute(db.get_ref())
    .await?;

    // Call the sidecar (which forwards to the real payment provider).
    let adapter = SidecarAdapter::with_client(provider, &sidecar.0, (**http).clone());
    let pay_req = PaymentRequest {
        provider,
        amount_tambala: amount_tambala as u64,
        phone_number: account.phone.clone(),
        reference: txn_id.clone(),
    };

    let (new_status, txn_id_ext) = match adapter.initiate(&pay_req).await {
        Ok(result) => (result.status.to_string(), Some(result.txn_id)),
        Err(e) => {
            tracing::error!(uid = %uid, txn_id = %txn_id, error = %e, "payment initiation failed");
            sqlx::query(
                "UPDATE transactions SET status = 'failed', updated_at = NOW() WHERE id = $1",
            )
            .bind(&txn_id)
            .execute(db.get_ref())
            .await?;
            return Err(AppError::Payment(e));
        }
    };

    sqlx::query(
        "UPDATE transactions SET status = $1, txn_id_ext = $2, updated_at = NOW() WHERE id = $3",
    )
    .bind(&new_status)
    .bind(&txn_id_ext)
    .bind(&txn_id)
    .execute(db.get_ref())
    .await?;

    let txn = sqlx::query_as::<_, Transaction>("SELECT * FROM transactions WHERE id = $1")
        .bind(&txn_id)
        .fetch_one(db.get_ref())
        .await?;

    tracing::info!(
        uid = %uid, txn_id = %txn_id, status = %new_status,
        txn_id_ext = ?txn_id_ext, "tap payment initiated"
    );

    Ok(HttpResponse::Accepted().json(txn))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use httpmock::MockServer;
    use serde_json::json;

    async fn test_db() -> PgPool {
        let url = std::env::var("DATABASE_TEST_URL")
            .unwrap_or_else(|_| "postgres://zap:zap@localhost/zap_test".to_string());
        let pool = PgPool::connect(&url).await.expect("connect test db");
        sqlx::migrate!("./migrations").run(&pool).await.expect("migrate");
        // Clean state for each test run
        sqlx::query("TRUNCATE TABLE transactions, devices, accounts, readers RESTART IDENTITY CASCADE")
            .execute(&pool)
            .await
            .expect("truncate");
        pool
    }

    fn make_app(
        pool: PgPool,
        sidecar_url: String,
    ) -> actix_web::App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Config = (),
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
            InitError = (),
        >,
    > {
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(reqwest::Client::new()))
            .app_data(web::Data::new(SidecarUrl(sidecar_url)))
            .route("/tap", web::post().to(tap))
    }

    #[actix_web::test]
    async fn unknown_uid_returns_404() {
        let pool = test_db().await;
        let app = test::init_service(make_app(pool, "http://localhost:0".into())).await;
        let req = test::TestRequest::post()
            .uri("/tap")
            .set_json(json!({ "uid": "deadbeef" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status().as_u16(), 404);
    }

    #[actix_web::test]
    async fn invalid_uid_format_returns_422() {
        let pool = test_db().await;
        let app = test::init_service(make_app(pool, "http://localhost:0".into())).await;
        let req = test::TestRequest::post()
            .uri("/tap")
            .set_json(json!({ "uid": "xyz" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status().as_u16(), 422);
    }

    #[actix_web::test]
    async fn device_without_amount_returns_422() {
        let pool = test_db().await;
        sqlx::query(
            "INSERT INTO accounts (id, phone, provider) VALUES ('acc-1', '+265888000001', 'airtel')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO devices (uid, account_id) VALUES ('deadbeef', 'acc-1')")
            .execute(&pool)
            .await
            .unwrap();

        let app = test::init_service(make_app(pool, "http://localhost:0".into())).await;
        let req = test::TestRequest::post()
            .uri("/tap")
            .set_json(json!({ "uid": "deadbeef" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status().as_u16(), 422);
    }

    #[actix_web::test]
    async fn tap_calls_sidecar_and_returns_202() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method("POST").path("/payment/initiate");
            then.status(200).json_body(json!({
                "txn_id":         "ext-001",
                "status":         "pending",
                "provider":       "airtel",
                "amount_tambala": 100000
            }));
        });

        let pool = test_db().await;
        sqlx::query(
            "INSERT INTO accounts (id, phone, provider) VALUES ('acc-1', '+265888000001', 'airtel')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO devices (uid, account_id, amount_tambala) VALUES ('deadbeef', 'acc-1', 100000)",
        )
        .execute(&pool)
        .await
        .unwrap();

        let app = test::init_service(make_app(pool.clone(), server.base_url())).await;
        let req = test::TestRequest::post()
            .uri("/tap")
            .set_json(json!({ "uid": "deadbeef" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status().as_u16(), 202);

        let txn = sqlx::query_as::<_, Transaction>("SELECT * FROM transactions LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(txn.txn_id_ext.as_deref(), Some("ext-001"));
        assert_eq!(txn.status, "pending");
    }

    #[actix_web::test]
    async fn second_tap_within_30s_is_deduplicated() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method("POST").path("/payment/initiate");
            then.status(200).json_body(json!({
                "txn_id": "ext-002", "status": "pending",
                "provider": "airtel", "amount_tambala": 100000
            }));
        });

        let pool = test_db().await;
        sqlx::query(
            "INSERT INTO accounts (id, phone, provider) VALUES ('acc-1', '+265888000001', 'airtel')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO devices (uid, account_id, amount_tambala) VALUES ('deadbeef', 'acc-1', 100000)",
        )
        .execute(&pool)
        .await
        .unwrap();

        let app = test::init_service(make_app(pool.clone(), server.base_url())).await;

        for _ in 0..2 {
            let req = test::TestRequest::post()
                .uri("/tap")
                .set_json(json!({ "uid": "deadbeef" }))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status().as_u16(), 202);
        }

        mock.assert_calls(1);

        let count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM transactions")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 1);
    }

    #[actix_web::test]
    async fn sidecar_failure_marks_transaction_failed_and_returns_502() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method("POST").path("/payment/initiate");
            then.status(502).json_body(json!({ "error": "provider down", "code": "INITIATE_FAILED" }));
        });

        let pool = test_db().await;
        sqlx::query(
            "INSERT INTO accounts (id, phone, provider) VALUES ('acc-1', '+265888000001', 'airtel')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO devices (uid, account_id, amount_tambala) VALUES ('deadbeef', 'acc-1', 100000)",
        )
        .execute(&pool)
        .await
        .unwrap();

        let app = test::init_service(make_app(pool.clone(), server.base_url())).await;
        let req = test::TestRequest::post()
            .uri("/tap")
            .set_json(json!({ "uid": "deadbeef" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status().as_u16(), 502);

        let txn = sqlx::query_as::<_, Transaction>("SELECT * FROM transactions LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(txn.status, "failed");
    }
}
