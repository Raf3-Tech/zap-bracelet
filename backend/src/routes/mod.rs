use actix_web::web;

use crate::reader_auth::ReaderAuth;

pub mod accounts;
pub mod auth;
pub mod devices;
pub mod health;
pub mod me;
pub mod readers;
pub mod tap;
pub mod transactions;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health::health))
        .service(
            web::resource("/tap")
                .route(web::post().to(tap::tap))
                .wrap(ReaderAuth),
        )
        .service(
            web::scope("/api")
                .route("/readers",          web::post().to(readers::create))
                .route("/accounts",        web::post().to(accounts::create))
                .route("/accounts/{id}",   web::get().to(accounts::get))
                .route("/devices",         web::post().to(devices::register))
                .route("/devices/{uid}",   web::get().to(devices::get))
                .route("/devices/{uid}",   web::delete().to(devices::deregister))
                .route("/transactions",    web::get().to(transactions::list))
                .route("/transactions/{id}", web::get().to(transactions::get))
                // ── Customer auth ──────────────────────────────────────────
                .route("/auth/signup",     web::post().to(auth::signup))
                .route("/auth/login",      web::post().to(auth::login))
                .route("/auth/logout",     web::post().to(auth::logout))
                // ── Customer self-service (session-scoped) ─────────────────
                .route("/me",              web::get().to(me::get_me))
                .route("/me",              web::patch().to(me::update_me))
                .route("/me/limits",       web::patch().to(me::update_limits))
                .route("/me/pin",          web::post().to(me::change_pin))
                .route("/me/devices",      web::get().to(me::list_devices))
                .route("/me/devices",      web::post().to(me::claim_device))
                .route("/me/devices/{uid}", web::patch().to(me::update_device))
                .route("/me/devices/{uid}", web::delete().to(me::deregister_device))
                .route("/me/transactions", web::get().to(me::list_transactions))
                .route("/me/wifi",         web::post().to(me::buy_wifi)),
        );
}
