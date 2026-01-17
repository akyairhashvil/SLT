// Universal identifier for all entities
use serde::{Deserialize, Serialize};

pub type EntityId = uuid::Uuid;

// Every entity can be tagged
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: EntityId,
    pub name: String,
    pub color: Option<String>,
}

// Universal timestamp handling
#[derive(Debug, Clone)]
pub struct Timestamp {
    pub utc: chrono::DateTime<chrono::Utc>,
    pub local_offset: chrono::FixedOffset,
}

// Base trait for all trackable entities
pub trait Trackable {
    fn id(&self) -> EntityId;
    fn created_at(&self) -> Timestamp;
    fn updated_at(&self) -> Timestamp;
    fn tags(&self) -> &[Tag];
}
