use rusqlite::Connection;

pub fn run_migrations(conn: &Connection) -> anyhow::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tags (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            color TEXT
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS entity_tags (
            entity_id TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            tag_id TEXT NOT NULL REFERENCES tags(id),
            PRIMARY KEY (entity_id, tag_id)
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS finance_categories (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            parent_id TEXT REFERENCES finance_categories(id),
            budget_monthly REAL,
            budget_currency TEXT
        )",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO finance_categories (id, name, budget_monthly, budget_currency) VALUES ('00000000-0000-0000-0000-000000000000', 'General', NULL, 'USD')",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS finance_expenses (
            id TEXT PRIMARY KEY,
            timestamp_utc TEXT NOT NULL,
            local_offset INTEGER NOT NULL,
            amount REAL NOT NULL,
            currency TEXT NOT NULL DEFAULT 'USD',
            category_id TEXT REFERENCES finance_categories(id),
            vendor TEXT,
            notes TEXT,
            is_tax_relevant INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS finance_incomes (
            id TEXT PRIMARY KEY,
            timestamp_utc TEXT NOT NULL,
            local_offset INTEGER NOT NULL,
            amount REAL NOT NULL,
            currency TEXT NOT NULL DEFAULT 'USD',
            source TEXT NOT NULL,
            category_id TEXT REFERENCES finance_categories(id),
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS health_meals (
            id TEXT PRIMARY KEY,
            timestamp_utc TEXT NOT NULL,
            local_offset INTEGER NOT NULL,
            description TEXT NOT NULL,
            calories INTEGER,
            protein_g REAL,
            carbs_g REAL,
            fat_g REAL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS health_sleep (
            id TEXT PRIMARY KEY,
            sleep_time_utc TEXT NOT NULL,
            wake_time_utc TEXT NOT NULL,
            local_offset INTEGER NOT NULL,
            quality INTEGER CHECK (quality BETWEEN 1 AND 5),
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS productivity_tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT,
            status TEXT NOT NULL DEFAULT 'pending',
            due_date TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS productivity_time_entries (
            id TEXT PRIMARY KEY,
            task_id TEXT REFERENCES productivity_tasks(id),
            start_time_utc TEXT NOT NULL,
            end_time_utc TEXT,
            duration_minutes INTEGER,
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    Ok(())
}
