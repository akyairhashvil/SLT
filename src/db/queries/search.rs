use rusqlite::params;

#[derive(Debug)]
pub struct SearchResult {
    pub entity_type: String,
    pub entity_id: String,
    pub content: String,
}

pub fn search_entries(
    conn: &rusqlite::Connection,
    query: &str,
) -> anyhow::Result<Vec<SearchResult>> {
    let mut stmt = conn.prepare("SELECT entity_type, entity_id, content FROM entries_fts WHERE entries_fts MATCH ? ORDER BY rank")?;
    let results = stmt.query_map(params![query], |row| {
        Ok(SearchResult {
            entity_type: row.get(0)?,
            entity_id: row.get(1)?,
            content: row.get(2)?,
        })
    })?;
    results.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn insert_fts_entry(
    conn: &rusqlite::Connection,
    content: &str,
    entity_type: &str,
    entity_id: &str,
) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO entries_fts (content, entity_type, entity_id) VALUES (?, ?, ?)",
        params![content, entity_type, entity_id],
    )?;
    Ok(())
}

pub fn delete_fts_entry(
    conn: &rusqlite::Connection,
    entity_type: &str,
    entity_id: &str,
) -> anyhow::Result<()> {
    conn.execute(
        "DELETE FROM entries_fts WHERE entity_type = ? AND entity_id = ?",
        params![entity_type, entity_id],
    )?;
    Ok(())
}
