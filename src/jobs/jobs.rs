use axum::{Json, extract::State, http::StatusCode};
use sqlx::{PgPool, error};
use crate::models::models::jobstruct;


pub async fn post_jobs(
    State(pool): State<PgPool>,
    Json(job): Json<jobstruct>,
) -> StatusCode {
    let result = sqlx::query("INSERT INTO jobstable (jobid, status, maxretries) VALUES ($1, $2, $3)")
        .bind(job.jobid)
        .bind(job.status)
        .bind(job.maxretries)
        .execute(&pool)
        .await; 
    StatusCode::OK
}