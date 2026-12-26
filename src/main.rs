mod handlers;
mod models;
mod utils;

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
    dotenv().ok();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let app = Router::new()
        .route("/health", get(get_health))
        .route("/question/{id}", get(get_question))
        .route("/questions", get(get_questions))
        .route("/question/{id}", delete(delete_question))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();

    serve(listener, app).await.unwrap();
}
