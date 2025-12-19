use crate::{healthcheck::healthcheck_model::check_status};

use axum::{
    response::{IntoResponse, Response},
    Json,
};

pub async fn health_check_handler() -> Response {
    {Json(check_status())}.into_response()
}
