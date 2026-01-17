use crate::domain::common::{EntityId, Tag, Timestamp};

#[derive(Debug, Clone)]
pub enum ProductivityEntry {
    Task {
        id: EntityId,
        title: String,
        description: Option<String>,
        status: TaskStatus,
        due_date: Option<Timestamp>,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
    TimeEntry {
        id: EntityId,
        task_id: Option<EntityId>,
        start_time: Timestamp,
        end_time: Option<Timestamp>,
        duration_minutes: Option<u32>,
        notes: Option<String>,
        tags: Vec<Tag>,
        created_at: Timestamp,
        updated_at: Timestamp,
    },
}

#[derive(Debug, Clone)]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "pending"),
            TaskStatus::InProgress => write!(f, "in_progress"),
            TaskStatus::Completed => write!(f, "completed"),
        }
    }
}

impl crate::domain::common::Trackable for ProductivityEntry {
    fn id(&self) -> EntityId {
        match self {
            ProductivityEntry::Task { id, .. } => *id,
            ProductivityEntry::TimeEntry { id, .. } => *id,
        }
    }

    fn created_at(&self) -> Timestamp {
        match self {
            ProductivityEntry::Task { created_at, .. } => created_at.clone(),
            ProductivityEntry::TimeEntry { created_at, .. } => created_at.clone(),
        }
    }

    fn updated_at(&self) -> Timestamp {
        match self {
            ProductivityEntry::Task { updated_at, .. } => updated_at.clone(),
            ProductivityEntry::TimeEntry { updated_at, .. } => updated_at.clone(),
        }
    }

    fn tags(&self) -> &[Tag] {
        match self {
            ProductivityEntry::Task { tags, .. } => tags,
            ProductivityEntry::TimeEntry { tags, .. } => tags,
        }
    }
}
