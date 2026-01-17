use crate::domain::common::Tag;
use rusqlite::params;

pub fn insert_tag(conn: &rusqlite::Connection, tag: &Tag) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO tags (id, name, color) VALUES (?, ?, ?)",
        params![tag.id.to_string(), tag.name, tag.color],
    )?;
    Ok(())
}

pub fn get_tags(conn: &rusqlite::Connection) -> anyhow::Result<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags")?;
    let tags = stmt.query_map([], |row| {
        Ok(Tag {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            name: row.get(1)?,
            color: row.get(2)?,
        })
    })?;
    tags.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_tag_by_id(conn: &rusqlite::Connection, id: &uuid::Uuid) -> anyhow::Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags WHERE id = ?")?;
    let mut rows = stmt.query_map(params![id.to_string()], |row| {
        Ok(Tag {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            name: row.get(1)?,
            color: row.get(2)?,
        })
    })?;
    Ok(rows.next().transpose()?)
}

pub fn get_tag_by_name(conn: &rusqlite::Connection, name: &str) -> anyhow::Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags WHERE name = ?")?;
    let mut rows = stmt.query_map(params![name], |row| {
        Ok(Tag {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            name: row.get(1)?,
            color: row.get(2)?,
        })
    })?;
    Ok(rows.next().transpose()?)
}

pub fn associate_tag(
    conn: &rusqlite::Connection,
    entity_id: &uuid::Uuid,
    tag_id: &uuid::Uuid,
    entity_type: &str,
) -> anyhow::Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO entity_tags (entity_id, entity_type, tag_id) VALUES (?, ?, ?)",
        params![entity_id.to_string(), entity_type, tag_id.to_string()],
    )?;
    Ok(())
}

pub fn disassociate_tag(
    conn: &rusqlite::Connection,
    entity_id: &uuid::Uuid,
    tag_id: &uuid::Uuid,
) -> anyhow::Result<()> {
    conn.execute(
        "DELETE FROM entity_tags WHERE entity_id = ? AND tag_id = ?",
        params![entity_id.to_string(), tag_id.to_string()],
    )?;
    Ok(())
}

pub fn get_entity_tags(
    conn: &rusqlite::Connection,
    entity_id: &uuid::Uuid,
    entity_type: &str,
) -> anyhow::Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color FROM tags t JOIN entity_tags et ON t.id = et.tag_id WHERE et.entity_id = ? AND et.entity_type = ?",
    )?;
    let tags = stmt.query_map(params![entity_id.to_string(), entity_type], |row| {
        Ok(Tag {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            name: row.get(1)?,
            color: row.get(2)?,
        })
    })?;
    tags.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}
