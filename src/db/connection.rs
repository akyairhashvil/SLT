use std::path::PathBuf;

use rusqlite::Connection;

use crate::config::paths::data_dir;
use crate::config::settings::Settings;

pub fn establish_connection(settings: &Settings) -> anyhow::Result<Connection> {
    let db_path = settings
        .database_path
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            data_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("slt.db")
        });

    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let conn = Connection::open(db_path)?;
    Ok(conn)
}
