use crate::app_state::AppState;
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
