use crate::domain::prompt::Prompt;
use rusqlite::params;

pub fn insert_prompt(conn: &rusqlite::Connection, prompt: &Prompt) -> anyhow::Result<uuid::Uuid> {
    conn.execute(
        "INSERT INTO prompts (id, title, content, version, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        params![
            prompt.id.to_string(),
            prompt.title,
            prompt.content,
            prompt.version,
            prompt.created_at.utc.to_rfc3339(),
            prompt.updated_at.utc.to_rfc3339()
        ],
    )?;
    Ok(prompt.id)
}

pub fn get_prompts(conn: &rusqlite::Connection) -> anyhow::Result<Vec<Prompt>> {
    let mut stmt =
        conn.prepare("SELECT id, title, content, version, created_at, updated_at FROM prompts")?;
    let prompts = stmt.query_map([], |row| {
        Ok(Prompt {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            title: row.get(1)?,
            content: row.get(2)?,
            version: row.get(3)?,
            created_at: crate::domain::common::Timestamp {
                utc: row.get::<_, String>(4)?.parse().unwrap(),
                local_offset: chrono::FixedOffset::east_opt(0).unwrap(), // TODO
            },
            updated_at: crate::domain::common::Timestamp {
                utc: row.get::<_, String>(5)?.parse().unwrap(),
                local_offset: chrono::FixedOffset::east_opt(0).unwrap(),
            },
        })
    })?;
    prompts.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_prompt_by_id(
    conn: &rusqlite::Connection,
    id: &uuid::Uuid,
) -> anyhow::Result<Option<Prompt>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, version, created_at, updated_at FROM prompts WHERE id = ?",
    )?;
    let mut rows = stmt.query_map(params![id.to_string()], |row| {
        Ok(Prompt {
            id: row.get::<_, String>(0)?.parse().unwrap(),
            title: row.get(1)?,
            content: row.get(2)?,
            version: row.get(3)?,
            created_at: crate::domain::common::Timestamp {
                utc: row.get::<_, String>(4)?.parse().unwrap(),
                local_offset: chrono::FixedOffset::east_opt(0).unwrap(),
            },
            updated_at: crate::domain::common::Timestamp {
                utc: row.get::<_, String>(5)?.parse().unwrap(),
                local_offset: chrono::FixedOffset::east_opt(0).unwrap(),
            },
        })
    })?;
    Ok(rows.next().transpose()?)
}

pub fn update_prompt(
    conn: &rusqlite::Connection,
    id: &uuid::Uuid,
    title: Option<&str>,
    content: Option<&str>,
) -> anyhow::Result<()> {
    if title.is_some() || content.is_some() {
        let now = chrono::Utc::now().to_rfc3339();
        let new_version = get_prompt_by_id(conn, id)?
            .map(|p| p.version + 1)
            .unwrap_or(1);
        let mut query = "UPDATE prompts SET version = ?, updated_at = ?".to_string();
        let mut params_vec = vec![
            rusqlite::types::Value::from(new_version),
            rusqlite::types::Value::from(now.clone()),
        ];
        if let Some(t) = title {
            query.push_str(", title = ?");
            params_vec.push(rusqlite::types::Value::Text(t.to_string()));
        }
        if let Some(c) = content {
            query.push_str(", content = ?");
            params_vec.push(rusqlite::types::Value::Text(c.to_string()));
        }
        query.push_str(" WHERE id = ?");
        params_vec.push(id.to_string().into());
        conn.execute(&query, rusqlite::params_from_iter(params_vec))?;
    }
    Ok(())
}

pub fn delete_prompt(conn: &rusqlite::Connection, id: &uuid::Uuid) -> anyhow::Result<()> {
    conn.execute("DELETE FROM prompts WHERE id = ?", params![id.to_string()])?;
    Ok(())
}
