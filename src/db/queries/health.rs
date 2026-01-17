use crate::domain::health::HealthEntry;
use rusqlite::params;

pub fn insert_meal(conn: &rusqlite::Connection, meal: &HealthEntry) -> anyhow::Result<uuid::Uuid> {
    if let HealthEntry::Meal {
        id,
        timestamp,
        description,
        calories,
        protein_g,
        carbs_g,
        fat_g,
        created_at,
        updated_at,
        ..
    } = meal
    {
        conn.execute(
            "INSERT INTO health_meals (id, timestamp_utc, local_offset, description, calories, protein_g, carbs_g, fat_g, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![id.to_string(), timestamp.utc.to_rfc3339(), timestamp.local_offset.local_minus_utc(), description, calories, protein_g, carbs_g, fat_g, created_at.utc.to_rfc3339(), updated_at.utc.to_rfc3339()],
        )?;
        Ok(*id)
    } else {
        unreachable!()
    }
}

pub fn insert_sleep(
    conn: &rusqlite::Connection,
    sleep: &HealthEntry,
) -> anyhow::Result<uuid::Uuid> {
    if let HealthEntry::Sleep {
        id,
        sleep_time,
        wake_time,
        quality,
        notes,
        created_at,
        updated_at,
        ..
    } = sleep
    {
        conn.execute(
            "INSERT INTO health_sleep (id, sleep_time_utc, wake_time_utc, local_offset, quality, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![id.to_string(), sleep_time.utc.to_rfc3339(), wake_time.utc.to_rfc3339(), sleep_time.local_offset.local_minus_utc(), quality, notes.as_ref(), created_at.utc.to_rfc3339(), updated_at.utc.to_rfc3339()],
        )?;
        Ok(*id)
    } else {
        unreachable!()
    }
}

pub fn insert_exercise(
    conn: &rusqlite::Connection,
    exercise: &HealthEntry,
) -> anyhow::Result<uuid::Uuid> {
    if let HealthEntry::Exercise {
        id,
        timestamp,
        modality,
        duration_minutes,
        intensity,
        notes,
        created_at,
        updated_at,
        ..
    } = exercise
    {
        conn.execute(
            "INSERT INTO health_exercise (id, timestamp_utc, local_offset, modality, duration_minutes, intensity, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![id.to_string(), timestamp.utc.to_rfc3339(), timestamp.local_offset.local_minus_utc(), modality, duration_minutes, intensity, notes.as_ref(), created_at.utc.to_rfc3339(), updated_at.utc.to_rfc3339()],
        )?;
        Ok(*id)
    } else {
        unreachable!()
    }
}

pub fn get_recent_meals(
    conn: &rusqlite::Connection,
    limit: usize,
) -> anyhow::Result<Vec<(String, Option<u32>)>> {
    let mut stmt = conn.prepare(
        "SELECT description, calories FROM health_meals ORDER BY timestamp_utc DESC LIMIT ?",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<u32>>(1)?))
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_recent_exercises(
    conn: &rusqlite::Connection,
    limit: usize,
) -> anyhow::Result<Vec<(String, u32)>> {
    let mut stmt = conn.prepare("SELECT modality, duration_minutes FROM health_exercise ORDER BY timestamp_utc DESC LIMIT ?")?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_recent_water(conn: &rusqlite::Connection, limit: usize) -> anyhow::Result<Vec<u32>> {
    let mut stmt =
        conn.prepare("SELECT amount_ml FROM health_water ORDER BY timestamp_utc DESC LIMIT ?")?;
    let rows = stmt.query_map(params![limit as i64], |row| Ok(row.get::<_, u32>(0)?))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn insert_water(
    conn: &rusqlite::Connection,
    water: &HealthEntry,
) -> anyhow::Result<uuid::Uuid> {
    if let HealthEntry::Water {
        id,
        timestamp,
        amount_ml,
        created_at,
        updated_at,
        ..
    } = water
    {
        conn.execute(
            "INSERT INTO health_water (id, timestamp_utc, local_offset, amount_ml, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
            params![id.to_string(), timestamp.utc.to_rfc3339(), timestamp.local_offset.local_minus_utc(), amount_ml, created_at.utc.to_rfc3339(), updated_at.utc.to_rfc3339()],
        )?;
        Ok(*id)
    } else {
        unreachable!()
    }
}
