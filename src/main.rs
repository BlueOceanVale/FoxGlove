use axum::{Router, routing::{get, post}};

mod health;
mod models;
mod jobs;

use crate::health::health::health;
use crate::jobs::jobs::post_jobs;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/jobs", post(post_jobs));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
