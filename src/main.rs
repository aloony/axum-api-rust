mod app_state;
mod handlers;
mod models;
mod utils;

use std::sync::Arc;

use app_state::AppState;
use axum::{
    Router,
    routing::{delete, get, post},
    serve,
};
use dotenvy::dotenv;
use handlers::*;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    dotenv().unwrap();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let app_state = AppState { db: Arc::new(pool) };

    let app = Router::new()
        .route("/health", get(get_health))
        .route("/question/{id}", get(get_question))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();

    serve(listener, app).await.unwrap();
}
