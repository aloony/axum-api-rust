use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateQuestionSerializer {
    pub title: String,
    pub description: String,
}
