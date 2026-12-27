use crate::app;
use axum::{body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Fire one request at a fresh router; returns (status, json body or Null).
async fn send(pool: &PgPool, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body.map_or(Body::empty(), |b| Body::from(b.to_string())))
        .unwrap();
    let res = app(pool.clone()).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn new_question(pool: &PgPool) -> String {
    let (status, q) = send(
        pool,
        "POST",
        "/questions",
        Some(json!({"title": "t", "description": "d"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    q["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn create_and_get_question(pool: PgPool) {
    let id = new_question(&pool).await;
    let (status, q) = send(&pool, "GET", &format!("/questions/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(q["title"], "t");
}

#[sqlx::test]
async fn get_missing_question_is_404(pool: PgPool) {
    let (status, _) = send(&pool, "GET", &format!("/questions/{}", Uuid::nil()), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn create_answer_ok(pool: PgPool) {
    let qid = new_question(&pool).await;
    let (status, a) = send(
        &pool,
        "POST",
        "/answers",
        Some(json!({"question_id": qid, "content": "hi"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(a["question_id"], qid);
}

#[sqlx::test]
async fn answer_with_missing_question_is_422(pool: PgPool) {
    let body = json!({"question_id": Uuid::nil(), "content": "hi"});
    let (status, _) = send(&pool, "POST", "/answers", Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn deleting_question_cascades_to_answers(pool: PgPool) {
    let qid = new_question(&pool).await;
    send(
        &pool,
        "POST",
        "/answers",
        Some(json!({"question_id": qid, "content": "hi"})),
    )
    .await;
    let (status, _) = send(&pool, "DELETE", &format!("/questions/{qid}"), None).await;
    assert_eq!(status, StatusCode::OK);
    let n: i64 = sqlx::query_scalar("select count(*) from answers")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}
