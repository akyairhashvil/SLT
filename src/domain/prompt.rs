use uuid::Uuid;

use crate::domain::common::Timestamp;

#[derive(Debug, Clone)]
pub struct Prompt {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub version: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
