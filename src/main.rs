mod handlers;
mod models;
mod serializers;
#[cfg(test)]
mod tests;
mod utils;

use axum::{
    Router,
    routing::{get, post},
    serve,
};
use dotenvy::dotenv;
use handlers::*;
use sqlx::{PgPool, postgres::PgPoolOptions};

pub fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(get_health))
        .route("/questions", post(create_question).get(get_questions))
        .route("/questions/{id}", get(get_question).delete(delete_question))
        .route("/answers", post(create_answer).get(get_answers))
        .route("/answers/{id}", get(get_answer).delete(delete_answer))
        .with_state(pool)
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();

    serve(listener, app(pool)).await.unwrap();
}
