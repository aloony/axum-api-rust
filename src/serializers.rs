use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateQuestionSerializer {
    pub title: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct CreateAnswerSerializer {
    pub question_id: Uuid,
    pub content: String,
}
