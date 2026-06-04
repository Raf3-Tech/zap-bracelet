use actix_web::{middleware, web, App, HttpServer};
use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

mod adapters;
mod customer_auth;
mod error;
mod models;
mod reader_auth;
mod routes;
mod sidecar_adapter;
mod uid;

use sidecar_adapter::SidecarUrl;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();

    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://zap:zap@localhost/zap".to_string());

    let pool = PgPool::connect(&db_url)
        .await
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    let sidecar_url = SidecarUrl(
        std::env::var("SIDECAR_URL")
            .unwrap_or_else(|_| "http://localhost:3001".to_string()),
    );
    let http_client = reqwest::Client::new();

    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        addr = "0.0.0.0:8080",
        "ZAP backend ready"
    );

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(http_client.clone()))
            .app_data(web::Data::new(SidecarUrl(sidecar_url.0.clone())))
            .wrap(middleware::Logger::default())
            .configure(routes::configure)
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
