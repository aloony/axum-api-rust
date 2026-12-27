use crate::models::{Answer, Question};
use crate::serializers::*;
use crate::utils::error_to_status_code;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn get_health() -> String {
    "Healthy, all is good".to_string()
}

// Questions CRUD
pub async fn create_question(
    State(db): State<PgPool>,
    Json(CreateQuestionSerializer { title, description }): Json<CreateQuestionSerializer>,
) -> Result<Json<Question>, StatusCode> {
    sqlx::query_as!(
        Question,
        "
            insert into questions (title, description)
            values ($1, $2) returning *
        ",
        title,
        description
    )
    .fetch_one(&db)
    .await
    .map(Json)
    .map_err(error_to_status_code)
}

pub async fn get_question(
    State(db): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Question>, StatusCode> {
    sqlx::query_as!(Question, "select * from questions where id = $1", id)
        .fetch_one(&db)
        .await
        .map(Json)
        .map_err(error_to_status_code)
}

pub async fn get_questions(State(db): State<PgPool>) -> Result<Json<Vec<Question>>, StatusCode> {
    sqlx::query_as!(Question, "select * from questions")
        .fetch_all(&db)
        .await
        .map(Json)
        .map_err(error_to_status_code)
}

pub async fn delete_question(
    State(db): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<(), StatusCode> {
    sqlx::query!("delete from questions where id=$1", id)
        .execute(&db)
        .await
        .map(|_| ())
        .map_err(error_to_status_code)
}

// Answers CRUD
pub async fn create_answer(
    State(db): State<PgPool>,
    Json(CreateAnswerSerializer {
        question_id,
        content,
    }): Json<CreateAnswerSerializer>,
) -> Result<Json<Answer>, StatusCode> {
    sqlx::query_as!(
        Answer,
        "insert into answers (question_id, content) values ($1, $2) returning *",
        question_id,
        content,
    )
    .fetch_one(&db)
    .await
    .map(Json)
    .map_err(error_to_status_code)
}

pub async fn get_answer(
    State(db): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Answer>, StatusCode> {
    sqlx::query_as!(Answer, "select * from answers where id=$1", id)
        .fetch_one(&db)
        .await
        .map(Json)
        .map_err(error_to_status_code)
}

pub async fn get_answers(State(db): State<PgPool>) -> Result<Json<Vec<Answer>>, StatusCode> {
    sqlx::query_as!(Answer, "select * from answers")
        .fetch_all(&db)
        .await
        .map(Json)
        .map_err(error_to_status_code)
}

pub async fn delete_answer(
    State(db): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<(), StatusCode> {
    sqlx::query!("delete from answers where id=$1", id)
        .execute(&db)
        .await
        .map(|_| ())
        .map_err(error_to_status_code)
}
