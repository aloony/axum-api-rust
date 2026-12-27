use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::PlainDateTime;
use uuid::Uuid;

#[derive(FromRow, Serialize, Deserialize)]
pub struct Question {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub created_at: PlainDateTime,
}

#[derive(FromRow, Serialize, Deserialize)]
pub struct Answer {
    pub id: Uuid,
    pub question_id: Uuid,
    pub content: String,
    pub created_at: PlainDateTime,
}
