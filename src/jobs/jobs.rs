use axum::{Json, http::StatusCode};

use crate::models::models::jobstruct;

pub async fn post_jobs(
    Json(_job): Json<jobstruct>,
) -> StatusCode {
    StatusCode::OK
}