use axum::{Router, routing::{get, post}};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;    
use std::env;

mod health;
mod models;
mod jobs;

use crate::health::health::health;
use crate::jobs::jobs::post_jobs;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to Postgres");

    let app = Router::new()
        .route("/health", get(health))
        .route("/jobs", post(post_jobs))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
