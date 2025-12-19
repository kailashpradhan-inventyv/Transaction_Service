use std::time::Duration;

use axum::{error_handling::HandleErrorLayer, BoxError, Router};
use reqwest::StatusCode;
use tower::{timeout::TimeoutLayer, ServiceBuilder};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
};

use crate::healthcheck::get_status_routes;

pub fn get_routes() -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any) // Allow requests from any origin
        .allow_methods(Any) // Allow all HTTP methods
        .allow_headers(Any); // Allow all headers
    Router::new()
        .layer(cors)
        .merge(get_status_routes())
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(|_: BoxError| async { StatusCode::REQUEST_TIMEOUT }))
                .layer(TimeoutLayer::new(Duration::from_secs(300)))
                .layer(CompressionLayer::new().gzip(true)),
        )
}
