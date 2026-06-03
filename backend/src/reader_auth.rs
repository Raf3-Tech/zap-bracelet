use std::{
    future::{ready, Ready},
    rc::Rc,
    task::{Context, Poll},
};

use actix_web::{
    body::{EitherBody, MessageBody},
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    web, Error, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

pub struct ReaderAuth;

impl<S, B> Transform<S, ServiceRequest> for ReaderAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Transform = ReaderAuthMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(ReaderAuthMiddleware { service: Rc::new(service) }))
    }
}

pub struct ReaderAuthMiddleware<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for ReaderAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        Box::pin(async move {
            let device_id = req
                .headers()
                .get("X-Device-ID")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let device_secret = req
                .headers()
                .get("X-Device-Secret")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);

            let (id, secret) = match (device_id, device_secret) {
                (Some(id), Some(s)) => (id, s),
                _ => {
                    let (req, _) = req.into_parts();
                    let resp = HttpResponse::Unauthorized()
                        .json(json!({"error": "missing X-Device-ID or X-Device-Secret"}))
                        .map_into_right_body();
                    return Ok(ServiceResponse::new(req, resp));
                }
            };

            let secret_hash = {
                let mut h = Sha256::new();
                h.update(secret.as_bytes());
                format!("{:x}", h.finalize())
            };

            let pool = req
                .app_data::<web::Data<PgPool>>()
                .cloned()
                .expect("PgPool not in app data");

            let found: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM readers WHERE device_id = $1 AND secret_hash = $2)",
            )
            .bind(&id)
            .bind(&secret_hash)
            .fetch_one(pool.get_ref())
            .await
            .unwrap_or(false);

            if !found {
                let (req, _) = req.into_parts();
                let resp = HttpResponse::Forbidden()
                    .json(json!({"error": "invalid device credentials"}))
                    .map_into_right_body();
                return Ok(ServiceResponse::new(req, resp));
            }

            let res = svc.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}
