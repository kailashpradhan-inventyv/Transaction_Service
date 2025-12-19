use axum::{routing::get, Router};

pub mod healthcheck_model;
pub mod healthcheck_service;
use healthcheck_service::health_check_handler;

pub fn get_status_routes() -> Router {
    Router::new().route("/health/check", get(health_check_handler))
}
