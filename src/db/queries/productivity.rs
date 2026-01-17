use crate::domain::common::Timestamp;
use crate::domain::productivity::{ProductivityEntry, TaskStatus};
use chrono::{FixedOffset, Utc};
use rusqlite::params;
use rusqlite::OptionalExtension;
use uuid::Uuid;

pub fn insert_task(
    conn: &rusqlite::Connection,
    task: &ProductivityEntry,
) -> anyhow::Result<uuid::Uuid> {
    if let ProductivityEntry::Task {
        id,
        title,
        description,
        status,
        due_date,
        created_at,
        updated_at,
        ..
    } = task
    {
        conn.execute(
            "INSERT INTO productivity_tasks (id, title, description, status, due_date, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                id.to_string(),
                title,
                description.as_ref(),
                status.to_string(),
                if let Some(d) = due_date { Some(d.utc.to_rfc3339()) } else { None },
                created_at.utc.to_rfc3339(),
                updated_at.utc.to_rfc3339()
            ],
        )?;
        Ok(*id)
    } else {
        unreachable!()
    }
}

pub fn get_tasks(conn: &rusqlite::Connection) -> anyhow::Result<Vec<ProductivityEntry>> {
    let mut stmt = conn.prepare("SELECT id, title, description, status, due_date, created_at, updated_at FROM productivity_tasks")?;
    let rows = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let title: String = row.get(1)?;
        let description: Option<String> = row.get(2)?;
        let status_str: String = row.get(3)?;
        let due_date: Option<String> = row.get(4)?;
        let created_at: String = row.get(5)?;
        let updated_at: String = row.get(6)?;
        let status = match status_str.as_str() {
            "pending" => TaskStatus::Pending,
            "in_progress" => TaskStatus::InProgress,
            "completed" => TaskStatus::Completed,
            _ => TaskStatus::Pending,
        };
        Ok(ProductivityEntry::Task {
            id: uuid::Uuid::parse_str(&id).unwrap(),
            title,
            description,
            status,
            due_date: due_date.map(|d| {
                let dt = chrono::DateTime::parse_from_rfc3339(&d).unwrap();

                Timestamp {
                    utc: dt.with_timezone(&Utc),
                    local_offset: FixedOffset::east_opt(0).unwrap(),
                }
            }),

            tags: vec![], // TODO: fetch tags

            created_at: {
                let dt = chrono::DateTime::parse_from_rfc3339(&created_at).unwrap();

                Timestamp {
                    utc: dt.with_timezone(&Utc),
                    local_offset: FixedOffset::east_opt(0).unwrap(),
                }
            },

            updated_at: {
                let dt = chrono::DateTime::parse_from_rfc3339(&updated_at).unwrap();

                Timestamp {
                    utc: dt.with_timezone(&Utc),
                    local_offset: FixedOffset::east_opt(0).unwrap(),
                }
            },
        })
    })?;
    Ok(rows.map(|r| r.unwrap()).collect())
}

pub fn update_task_status(
    conn: &rusqlite::Connection,
    id: &uuid::Uuid,
    status: &TaskStatus,
) -> anyhow::Result<()> {
    conn.execute(
        "UPDATE productivity_tasks SET status = ?, updated_at = ? WHERE id = ?",
        params![
            status.to_string(),
            chrono::Utc::now().to_rfc3339(),
            id.to_string()
        ],
    )?;
    Ok(())
}

pub fn delete_task(conn: &rusqlite::Connection, id: &uuid::Uuid) -> anyhow::Result<()> {
    conn.execute(
        "DELETE FROM productivity_tasks WHERE id = ?",
        params![id.to_string()],
    )?;
    Ok(())
}

pub fn start_time_entry(
    conn: &rusqlite::Connection,
    task_id: Option<&uuid::Uuid>,
    notes: Option<&str>,
) -> anyhow::Result<uuid::Uuid> {
    let id = uuid::Uuid::new_v4();
    let now = chrono::Utc::now();
    conn.execute(
        "INSERT INTO productivity_time_entries (id, task_id, start_time_utc, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        params![
            id.to_string(),
            task_id.map(|id| id.to_string()),
            now.to_rfc3339(),
            notes,
            now.to_rfc3339(),
            now.to_rfc3339()
        ],
    )?;
    Ok(id)
}

pub fn stop_time_entry(conn: &rusqlite::Connection, entry_id: &uuid::Uuid) -> anyhow::Result<()> {
    let now = chrono::Utc::now();
    // Get start time
    let start_time: String = conn.query_row(
        "SELECT start_time_utc FROM productivity_time_entries WHERE id = ?",
        params![entry_id.to_string()],
        |row| row.get(0),
    )?;
    let start = chrono::DateTime::parse_from_rfc3339(&start_time)
        .unwrap()
        .with_timezone(&chrono::Utc);
    let duration = (now - start).num_minutes() as u32;
    conn.execute(
        "UPDATE productivity_time_entries SET end_time_utc = ?, duration_minutes = ?, updated_at = ? WHERE id = ?",
        params![now.to_rfc3339(), duration, now.to_rfc3339(), entry_id.to_string()],
    )?;
    Ok(())
}

pub fn get_active_time_entry(conn: &rusqlite::Connection) -> anyhow::Result<Option<uuid::Uuid>> {
    let id: Option<String> = conn.query_row(
        "SELECT id FROM productivity_time_entries WHERE end_time_utc IS NULL ORDER BY start_time_utc DESC LIMIT 1",
        [],
        |row| row.get(0),
    ).optional()?;
    Ok(id.as_ref().map(|s| Uuid::parse_str(s).unwrap()))
}
