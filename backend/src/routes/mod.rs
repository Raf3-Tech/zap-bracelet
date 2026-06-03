use actix_web::web;

use crate::reader_auth::ReaderAuth;

pub mod accounts;
pub mod devices;
pub mod health;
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
                .route("/transactions/{id}", web::get().to(transactions::get)),
        );
}
