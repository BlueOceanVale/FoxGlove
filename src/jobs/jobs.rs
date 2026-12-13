use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;
use crate::models::models::{jobstruct, jobtype};


pub async fn post_jobs(
    State(pool): State<PgPool>,
    Json(job): Json<jobstruct>,
) -> StatusCode {
    find_job_type(&job);

    let result = sqlx::query("INSERT INTO jobstable (jobid, status, maxretries) VALUES ($1, $2, $3)")
        .bind(job.jobid)
        .bind(job.status)
        .bind(job.maxretries)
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

async fn find_job_type(
    job: &jobstruct
) {
    match job.jobtype {
        jobtype::Email => {},
        jobtype::Files => {},
        jobtype::Report => {},
    }
}