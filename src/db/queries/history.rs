use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

#[derive(Debug)]
pub struct HistoryEntry {
    pub id: Uuid,
    pub operation: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub timestamp: String,
    pub data: Option<String>,
}

pub fn insert_history(
    conn: &rusqlite::Connection,
    operation: &str,
    entity_type: &str,
    entity_id: &str,
    data: Option<&str>,
) -> anyhow::Result<()> {
    let id = Uuid::new_v4();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO history (id, operation, entity_type, entity_id, timestamp, data) VALUES (?, ?, ?, ?, ?, ?)",
        params![id.to_string(), operation, entity_type, entity_id, now, data],
    )?;
    Ok(())
}

pub fn get_last_history(conn: &rusqlite::Connection) -> anyhow::Result<Option<HistoryEntry>> {
    let mut stmt = conn.prepare("SELECT id, operation, entity_type, entity_id, timestamp, data FROM history ORDER BY timestamp DESC LIMIT 1")?;
    let mut rows = stmt.query_map([], |row| {
        Ok(HistoryEntry {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            operation: row.get(1)?,
            entity_type: row.get(2)?,
            entity_id: row.get::<_, String>(3)?.parse().unwrap(),
            timestamp: row.get(4)?,
            data: row.get(5)?,
        })
    })?;
    Ok(rows.next().transpose()?)
}

pub fn delete_history(conn: &rusqlite::Connection, id: &Uuid) -> anyhow::Result<()> {
    conn.execute("DELETE FROM history WHERE id = ?", params![id.to_string()])?;
    Ok(())
}
