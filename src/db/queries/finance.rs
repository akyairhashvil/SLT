use anyhow::Result;
use chrono::{DateTime, FixedOffset, Utc};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::domain::common::Timestamp;
use crate::domain::finance::{Category, Currency, EntityId, FinanceEntry, Money};

pub fn insert_expense(conn: &rusqlite::Connection, entry: &FinanceEntry) -> Result<EntityId> {
    match entry {
        FinanceEntry::Expense {
            id,
            timestamp,
            amount,
            category_id,
            vendor,
            notes,
            is_tax_relevant,
            tags: _,
        } => {
            let id_str = id.to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO finance_expenses (id, timestamp_utc, local_offset, amount, currency, category_id, vendor, notes, is_tax_relevant, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    id_str,
                    timestamp.utc.to_rfc3339(),
                    timestamp.local_offset.local_minus_utc(),
                    amount.amount.to_string(),
                    format!("{:?}", amount.currency),
                    category_id.map(|id| id.to_string()),
                    vendor,
                    notes,
                    *is_tax_relevant as i32,
                    now,
                    now,
                ],
            )?;
            Ok(*id)
        }
        _ => unreachable!(),
    }
}

pub fn insert_income(conn: &rusqlite::Connection, entry: &FinanceEntry) -> Result<EntityId> {
    match entry {
        FinanceEntry::Income {
            id,
            timestamp,
            amount,
            source,
            category_id,
            notes,
            tags: _,
        } => {
            let id_str = id.to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO finance_incomes (id, timestamp_utc, local_offset, amount, currency, source, category_id, notes, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    id_str,
                    timestamp.utc.to_rfc3339(),
                    timestamp.local_offset.local_minus_utc(),
                    amount.amount.to_string(),
                    format!("{:?}", amount.currency),
                    source,
                    category_id.map(|id| id.to_string()),
                    notes,
                    now,
                    now,
                ],
            )?;
            Ok(*id)
        }
        _ => unreachable!(),
    }
}

pub fn insert_category(conn: &rusqlite::Connection, category: &Category) -> Result<EntityId> {
    let id_str = category.id.to_string();
    conn.execute(
        "INSERT INTO finance_categories (id, name, parent_id, budget_monthly, budget_currency)
         VALUES (?, ?, ?, ?, ?)",
        params![
            id_str,
            &category.name,
            category.parent_id.map(|id| id.to_string()),
            category
                .budget_monthly
                .as_ref()
                .map(|m| m.amount.to_string()),
            category
                .budget_monthly
                .as_ref()
                .map(|m| format!("{:?}", m.currency)),
        ],
    )?;
    Ok(category.id)
}

pub fn get_recent_expenses(
    conn: &rusqlite::Connection,
    limit: usize,
) -> Result<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT vendor, amount FROM finance_expenses ORDER BY timestamp_utc DESC LIMIT ?",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok((
            row.get::<_, Option<String>>(0)?.unwrap_or_default(),
            row.get::<_, String>(1)?,
        ))
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_recent_incomes(
    conn: &rusqlite::Connection,
    limit: usize,
) -> Result<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT source, amount FROM finance_incomes ORDER BY timestamp_utc DESC LIMIT ?",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}
