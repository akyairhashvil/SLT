use crate::domain::common::{EntityId, Tag, Timestamp};

#[derive(Debug, Clone)]
pub enum HealthEntry {
    Meal {
        id: EntityId,
        timestamp: Timestamp,
        description: String,
        calories: Option<u32>,
        protein_g: Option<f32>,
        carbs_g: Option<f32>,
        fat_g: Option<f32>,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
    Sleep {
        id: EntityId,
        sleep_time: Timestamp,
        wake_time: Timestamp,
        quality: Option<u8>, // 1-5
        notes: Option<String>,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
    Exercise {
        id: EntityId,
        timestamp: Timestamp,
        modality: String,
        duration_minutes: u32,
        intensity: Option<u8>, // 1-10
        notes: Option<String>,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
    Water {
        id: EntityId,
        timestamp: Timestamp,
        amount_ml: u32,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
    // ... other variants
}

impl crate::domain::common::Trackable for HealthEntry {
    fn id(&self) -> EntityId {
        match self {
            HealthEntry::Meal { id, .. } => *id,
            HealthEntry::Sleep { id, .. } => *id,
            HealthEntry::Exercise { id, .. } => *id,
            HealthEntry::Water { id, .. } => *id,
        }
    }

    fn created_at(&self) -> Timestamp {
        match self {
            HealthEntry::Meal { created_at, .. } => created_at.clone(),
            HealthEntry::Sleep { created_at, .. } => created_at.clone(),
            HealthEntry::Exercise { created_at, .. } => created_at.clone(),
            HealthEntry::Water { created_at, .. } => created_at.clone(),
        }
    }

    fn updated_at(&self) -> Timestamp {
        match self {
            HealthEntry::Meal { updated_at, .. } => updated_at.clone(),
            HealthEntry::Sleep { updated_at, .. } => updated_at.clone(),
            HealthEntry::Exercise { updated_at, .. } => updated_at.clone(),
            HealthEntry::Water { updated_at, .. } => updated_at.clone(),
        }
    }

    fn tags(&self) -> &[Tag] {
        match self {
            HealthEntry::Meal { tags, .. } => tags,
            HealthEntry::Sleep { tags, .. } => tags,
            HealthEntry::Exercise { tags, .. } => tags,
            HealthEntry::Water { tags, .. } => tags,
        }
    }
}
