use axum::{Json, extract::State, http::StatusCode};
use sqlx::{PgPool, FromRow};
use crate::models::models::{ClaimedJob, jobstruct, jobtype};
use crate::jobs::email::send_emails;
use crate::jobs::files::create_files;
use crate::jobs::reports::generate_report;

pub async fn post_jobs(
    State(pool): State<PgPool>,
    Json(job): Json<jobstruct>,
) -> StatusCode {

    let result = sqlx::query("INSERT INTO jobstable (jobid, status, maxretries, jobtype) VALUES ($1, pending, $3, $4)")
        .bind(&job.jobid)
        .bind(&job.maxretries)
        .bind(&job.jobtype)
        .execute(&pool)
        .await; 

    match result {
        Ok(_) => {
            StatusCode::CREATED
        },
        Err(err) => {
            eprintln!("Failed to insert jobs: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

async fn claim_next_job(
    pool: &PgPool
) -> Result<Option<ClaimedJob>, sqlx::Error> {
    let mut tx = pool.begin().await;
}