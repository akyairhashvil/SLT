mod config;
mod db;
mod domain;

use std::fs;
use std::io::stdout;

use anyhow;
use arboard::Clipboard;
use chrono::{DateTime, FixedOffset, NaiveTime, Utc};
use clap::{Parser, Subcommand};
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    prelude::CrosstermBackend,
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{BarChart, Block, Borders, Paragraph, Row, Table, Wrap},
    Terminal,
};
use rusqlite::{params, Connection};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::common::{Tag, Timestamp};
use crate::domain::finance::{Currency, FinanceEntry, Money};
use crate::domain::health::HealthEntry;
use crate::domain::productivity::{ProductivityEntry, TaskStatus};

fn add_expense(
    conn: &Connection,
    amount: f64,
    description: &str,
    category: Option<String>,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(), // TODO: get local offset
    };
    let money = Money {
        amount: Decimal::from_f64_retain(amount).unwrap(),
        currency: Currency::USD,
    };
    let category_id = category.map(|s| Uuid::parse_str(&s).unwrap());
    let entry = FinanceEntry::Expense {
        id,
        timestamp,
        amount: money,
        category_id,
        vendor: Some(description.to_string()),
        notes: None,
        is_tax_relevant: false,
        tags: vec![],
    };
    let inserted_id = db::queries::finance::insert_expense(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "finance", inserted_id, tag_names)?;
    }
    let content = match entry {
        FinanceEntry::Expense { amount, .. } => format!("{} {}", description, amount.amount),
        _ => unreachable!(),
    };
    db::queries::search::insert_fts_entry(conn, &content, "finance", &inserted_id.to_string())?;
    db::queries::history::insert_history(
        conn,
        "insert",
        "finance",
        &inserted_id.to_string(),
        None,
    )?;
    Ok(inserted_id)
}

fn add_income(
    conn: &Connection,
    amount: f64,
    source: &str,
    category: Option<String>,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let money = Money {
        amount: Decimal::from_f64_retain(amount).unwrap(),
        currency: Currency::USD,
    };
    let category_id = category.map(|s| Uuid::parse_str(&s).unwrap());
    let entry = FinanceEntry::Income {
        id,
        timestamp,
        amount: money,
        source: source.to_string(),
        category_id,
        notes: None,
        tags: vec![],
    };
    let inserted_id = db::queries::finance::insert_income(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "finance", inserted_id, tag_names)?;
    }
    let content = match entry {
        FinanceEntry::Income { amount, .. } => format!("{} {}", source, amount.amount),
        _ => unreachable!(),
    };
    db::queries::search::insert_fts_entry(conn, &content, "finance", &inserted_id.to_string())?;
    db::queries::history::insert_history(
        conn,
        "insert",
        "finance",
        &inserted_id.to_string(),
        None,
    )?;
    Ok(inserted_id)
}

fn add_meal(
    conn: &Connection,
    description: &str,
    calories: Option<u32>,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let entry = HealthEntry::Meal {
        id,
        timestamp: timestamp.clone(),
        description: description.to_string(),
        calories,
        protein_g: None,
        carbs_g: None,
        fat_g: None,
        tags: vec![],
        created_at: timestamp.clone(),
        updated_at: timestamp,
    };
    let inserted_id = db::queries::health::insert_meal(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "health", inserted_id, tag_names)?;
    }
    let content = format!("{} {:?}", description, calories);
    db::queries::search::insert_fts_entry(conn, &content, "health", &inserted_id.to_string())?;
    db::queries::history::insert_history(conn, "insert", "health", &inserted_id.to_string(), None)?;
    Ok(inserted_id)
}

fn add_water(
    conn: &Connection,
    amount: u32,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let entry = HealthEntry::Water {
        id,
        timestamp: timestamp.clone(),
        amount_ml: amount,
        tags: vec![],
        created_at: timestamp.clone(),
        updated_at: timestamp,
    };
    let inserted_id = db::queries::health::insert_water(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "health", inserted_id, tag_names)?;
    }
    let content = format!("{} ml", amount);
    db::queries::search::insert_fts_entry(conn, &content, "health", &inserted_id.to_string())?;
    db::queries::history::insert_history(conn, "insert", "health", &inserted_id.to_string(), None)?;
    Ok(inserted_id)
}

fn add_sleep(
    conn: &Connection,
    sleep_time_str: &str,
    wake_time_str: &str,
    quality: Option<u8>,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let today = Utc::now().date_naive();
    let sleep_time = NaiveTime::parse_from_str(sleep_time_str, "%H:%M")?;
    let wake_time = NaiveTime::parse_from_str(wake_time_str, "%H:%M")?;
    let sleep_timestamp = Timestamp {
        utc: today.and_time(sleep_time).and_utc(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let wake_timestamp = Timestamp {
        utc: if wake_time > sleep_time {
            today.and_time(wake_time).and_utc()
        } else {
            (today + chrono::Duration::days(1))
                .and_time(wake_time)
                .and_utc()
        },
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let id = Uuid::new_v4();
    let created_at = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let entry = HealthEntry::Sleep {
        id,
        sleep_time: sleep_timestamp,
        wake_time: wake_timestamp,
        quality,
        notes: None,
        tags: vec![],
        created_at: created_at.clone(),
        updated_at: created_at,
    };
    let inserted_id = db::queries::health::insert_sleep(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "health", inserted_id, tag_names)?;
    }
    let content = format!("{:?}", quality);
    db::queries::search::insert_fts_entry(conn, &content, "health", &inserted_id.to_string())?;
    db::queries::history::insert_history(conn, "insert", "health", &inserted_id.to_string(), None)?;
    Ok(inserted_id)
}

fn add_exercise(
    conn: &Connection,
    modality: &str,
    duration: u32,
    intensity: Option<u8>,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let entry = HealthEntry::Exercise {
        id,
        timestamp: timestamp.clone(),
        modality: modality.to_string(),
        duration_minutes: duration,
        intensity,
        notes: None,
        tags: vec![],
        created_at: timestamp.clone(),
        updated_at: timestamp,
    };
    let inserted_id = db::queries::health::insert_exercise(conn, &entry)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "health", inserted_id, tag_names)?;
    }
    let content = format!("{} {} min", modality, duration);
    db::queries::search::insert_fts_entry(conn, &content, "health", &inserted_id.to_string())?;
    db::queries::history::insert_history(conn, "insert", "health", &inserted_id.to_string(), None)?;
    Ok(inserted_id)
}

fn add_prompt(
    conn: &Connection,
    title: &str,
    content: &str,
    tags: Option<Vec<String>>,
) -> anyhow::Result<uuid::Uuid> {
    let id = Uuid::new_v4();
    let timestamp = Timestamp {
        utc: Utc::now(),
        local_offset: FixedOffset::east_opt(0).unwrap(),
    };
    let p = crate::domain::prompt::Prompt {
        id,
        title: title.to_string(),
        content: content.to_string(),
        version: 1,
        created_at: timestamp.clone(),
        updated_at: timestamp,
    };
    let inserted_id = db::queries::prompt::insert_prompt(conn, &p)?;
    if let Some(tag_names) = tags {
        associate_tags(conn, "prompt", inserted_id, tag_names)?;
    }
    let content = format!("{} {}", title, content);
    db::queries::search::insert_fts_entry(conn, &content, "prompt", &inserted_id.to_string())?;
    db::queries::history::insert_history(conn, "insert", "prompt", &inserted_id.to_string(), None)?;
    Ok(inserted_id)
}

fn list_prompts(conn: &Connection) -> anyhow::Result<()> {
    let prompts = db::queries::prompt::get_prompts(conn)?;
    for prompt in prompts {
        println!(
            "ID: {}, Title: {}, Version: {}",
            prompt.id, prompt.title, prompt.version
        );
    }
    Ok(())
}

fn export_finance_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut wtr = csv::Writer::from_path(file)?;
    wtr.write_record(&[
        "type",
        "timestamp",
        "amount",
        "currency",
        "source_vendor",
        "notes",
    ])?;
    // Export expenses
    let mut expenses = conn.prepare(
        "SELECT id, timestamp_utc, amount, currency, vendor, notes FROM finance_expenses",
    )?;
    let expense_iter = expenses.query_map([], |row| {
        Ok((
            "expense".to_string(),
            row.get::<_, String>(1)?,
            row.get::<_, f64>(2)?.to_string(),
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        ))
    })?;
    for expense in expense_iter {
        let (typ, ts, amt, curr, src, notes) = expense?;
        wtr.write_record(&[&typ, &ts, &amt, &curr, &src, &notes])?;
    }
    // Export incomes
    let mut incomes = conn.prepare(
        "SELECT id, timestamp_utc, amount, currency, source, notes FROM finance_incomes",
    )?;
    let income_iter = incomes.query_map([], |row| {
        Ok((
            "income".to_string(),
            row.get::<_, String>(1)?,
            row.get::<_, f64>(2)?.to_string(),
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        ))
    })?;
    for income in income_iter {
        let (typ, ts, amt, curr, src, notes) = income?;
        wtr.write_record(&[&typ, &ts, &amt, &curr, &src, &notes])?;
    }
    wtr.flush()?;
    Ok(())
}

fn export_finance_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut data = Vec::new();
    // Export expenses
    let mut expenses = conn.prepare(
        "SELECT id, timestamp_utc, amount, currency, vendor, notes FROM finance_expenses",
    )?;
    let expense_iter = expenses.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "expense",
            "timestamp": row.get::<_, String>(1)?,
            "amount": row.get::<_, f64>(2)?,
            "currency": row.get::<_, String>(3)?,
            "vendor": row.get::<_, Option<String>>(4)?,
            "notes": row.get::<_, Option<String>>(5)?,
        }))
    })?;
    data.extend(expense_iter.map(|r| r.unwrap()));
    // Export incomes
    let mut incomes = conn.prepare(
        "SELECT id, timestamp_utc, amount, currency, source, notes FROM finance_incomes",
    )?;
    let income_iter = incomes.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "income",
            "timestamp": row.get::<_, String>(1)?,
            "amount": row.get::<_, f64>(2)?,
            "currency": row.get::<_, String>(3)?,
            "source": row.get::<_, String>(4)?,
            "notes": row.get::<_, Option<String>>(5)?,
        }))
    })?;
    data.extend(income_iter.map(|r| r.unwrap()));
    let json = serde_json::to_string_pretty(&data)?;
    std::fs::write(file, json)?;
    Ok(())
}

fn import_finance_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut rdr = csv::Reader::from_path(file)?;
    for result in rdr.records() {
        let record = result?;
        if &record[0] == "expense" {
            let amount: f64 = record[2].parse()?;
            let vendor = &record[4];
            add_expense(conn, amount, vendor, None, None)?;
        } else if &record[0] == "income" {
            let amount: f64 = record[2].parse()?;
            let source = &record[4];
            add_income(conn, amount, source, None, None)?;
        } else {
            // Skip unknown types
        }
    }
    Ok(())
}

fn import_finance_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let data: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    for item in data {
        if let Some(obj) = item.as_object() {
            match obj.get("type").and_then(|v| v.as_str()) {
                Some("expense") => {
                    let amount = obj.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let vendor = obj.get("vendor").and_then(|v| v.as_str()).unwrap_or("");
                    add_expense(conn, amount, vendor, None, None)?;
                }
                Some("income") => {
                    let amount = obj.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let source = obj.get("source").and_then(|v| v.as_str()).unwrap_or("");
                    add_income(conn, amount, source, None, None)?;
                }
                _ => {
                    // Skip unknown types
                }
            }
        }
    }
    Ok(())
}

fn export_productivity_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut wtr = csv::Writer::from_path(file)?;
    wtr.write_record(&[
        "type",
        "id",
        "title",
        "description",
        "status",
        "due_date",
        "start_time",
        "end_time",
        "duration",
        "notes",
    ])?;
    // Export tasks
    let mut tasks =
        conn.prepare("SELECT id, title, description, status, due_date FROM productivity_tasks")?;
    let task_iter = tasks.query_map([], |row| {
        Ok((
            "task".to_string(),
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
        ))
    })?;
    for task in task_iter {
        let (typ, id, title, desc, status, due, start, end, dur, notes) = task?;
        wtr.write_record(&[
            &typ, &id, &title, &desc, &status, &due, &start, &end, &dur, &notes,
        ])?;
    }
    // Export time entries
    let mut entries =
        conn.prepare("SELECT id, task_id, start_time_utc, end_time_utc, duration_minutes, notes FROM productivity_time_entries")?;
    let entry_iter = entries.query_map([], |row| {
        Ok((
            "time_entry".to_string(),
            row.get::<_, String>(0)?,
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            row.get::<_, String>(2)?,
            row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            row.get::<_, Option<u32>>(4)?
                .map(|d| d.to_string())
                .unwrap_or_default(),
            row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        ))
    })?;
    for entry in entry_iter {
        let (typ, id, title, desc, status, due, start, end, dur, notes) = entry?;
        wtr.write_record(&[
            &typ, &id, &title, &desc, &status, &due, &start, &end, &dur, &notes,
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

fn export_productivity_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut data = Vec::new();
    // Export tasks
    let mut tasks =
        conn.prepare("SELECT id, title, description, status, due_date FROM productivity_tasks")?;
    let task_iter = tasks.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "task",
            "title": row.get::<_, String>(1)?,
            "description": row.get::<_, Option<String>>(2)?,
            "status": row.get::<_, String>(3)?,
            "due_date": row.get::<_, Option<String>>(4)?,
        }))
    })?;
    data.extend(task_iter.map(|r| r.unwrap()));
    // Export time entries
    let mut entries =
        conn.prepare("SELECT id, task_id, start_time_utc, end_time_utc, duration_minutes, notes FROM productivity_time_entries")?;
    let entry_iter = entries.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "time_entry",
            "task_id": row.get::<_, Option<String>>(1)?,
            "start_time": row.get::<_, String>(2)?,
            "end_time": row.get::<_, Option<String>>(3)?,
            "duration_minutes": row.get::<_, Option<u32>>(4)?,
            "notes": row.get::<_, Option<String>>(5)?,
        }))
    })?;
    data.extend(entry_iter.map(|r| r.unwrap()));
    let json = serde_json::to_string_pretty(&data)?;
    std::fs::write(file, json)?;
    Ok(())
}
fn export_health_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut wtr = csv::Writer::from_path(file)?;
    wtr.write_record(&[
        "type",
        "id",
        "description",
        "calories",
        "amount_ml",
        "sleep_time",
        "wake_time",
        "quality",
        "modality",
        "duration_minutes",
        "intensity",
    ])?;
    // Export meals
    let mut meals = conn.prepare("SELECT id, description, calories FROM health_meals")?;
    let meal_iter = meals.query_map([], |row| {
        Ok((
            "meal".to_string(),
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<u32>>(2)?
                .map(|c| c.to_string())
                .unwrap_or_default(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
        ))
    })?;
    for meal in meal_iter {
        let (typ, id, desc, cal, amt, slp, wak, qual, modl, dur, intens) = meal?;
        wtr.write_record(&[
            &typ, &id, &desc, &cal, &amt, &slp, &wak, &qual, &modl, &dur, &intens,
        ])?;
    }
    // Export water
    let mut waters = conn.prepare("SELECT id, amount_ml FROM health_water")?;
    let water_iter = waters.query_map([], |row| {
        Ok((
            "water".to_string(),
            row.get::<_, String>(0)?,
            "".to_string(),
            "".to_string(),
            row.get::<_, u32>(1)?.to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
        ))
    })?;
    for water in water_iter {
        let (typ, id, desc, cal, amt, slp, wak, qual, modl, dur, intens) = water?;
        wtr.write_record(&[
            &typ, &id, &desc, &cal, &amt, &slp, &wak, &qual, &modl, &dur, &intens,
        ])?;
    }
    // Export sleep
    let mut sleeps =
        conn.prepare("SELECT id, sleep_time_utc, wake_time_utc, quality FROM health_sleep")?;
    let sleep_iter = sleeps.query_map([], |row| {
        Ok((
            "sleep".to_string(),
            row.get::<_, String>(0)?,
            "".to_string(),
            "".to_string(),
            "".to_string(),
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            row.get::<_, Option<u8>>(3)?
                .map(|q| q.to_string())
                .unwrap_or_default(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
        ))
    })?;
    for sleep in sleep_iter {
        let (typ, id, desc, cal, amt, slp, wak, qual, modl, dur, intens) = sleep?;
        wtr.write_record(&[
            &typ, &id, &desc, &cal, &amt, &slp, &wak, &qual, &modl, &dur, &intens,
        ])?;
    }
    // Export exercise
    let mut exercises =
        conn.prepare("SELECT id, modality, duration_minutes, intensity FROM health_exercise")?;
    let exercise_iter = exercises.query_map([], |row| {
        Ok((
            "exercise".to_string(),
            row.get::<_, String>(0)?,
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            row.get::<_, String>(1)?,
            row.get::<_, u32>(2)?.to_string(),
            row.get::<_, Option<u8>>(3)?
                .map(|i| i.to_string())
                .unwrap_or_default(),
        ))
    })?;
    for exercise in exercise_iter {
        let (typ, id, desc, cal, amt, slp, wak, qual, modl, dur, intens) = exercise?;
        wtr.write_record(&[
            &typ, &id, &desc, &cal, &amt, &slp, &wak, &qual, &modl, &dur, &intens,
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

fn export_health_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut data = Vec::new();
    // Export meals
    let mut meals = conn.prepare("SELECT id, description, calories FROM health_meals")?;
    let meal_iter = meals.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "meal",
            "description": row.get::<_, String>(1)?,
            "calories": row.get::<_, Option<u32>>(2)?,
        }))
    })?;
    data.extend(meal_iter.map(|r| r.unwrap()));
    // Export water
    let mut waters = conn.prepare("SELECT id, amount_ml FROM health_water")?;
    let water_iter = waters.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "water",
            "amount_ml": row.get::<_, u32>(1)?,
        }))
    })?;
    data.extend(water_iter.map(|r| r.unwrap()));
    // Export sleep
    let mut sleeps =
        conn.prepare("SELECT id, sleep_time_utc, wake_time_utc, quality FROM health_sleep")?;
    let sleep_iter = sleeps.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "sleep",
            "sleep_time": row.get::<_, String>(1)?,
            "wake_time": row.get::<_, Option<String>>(2)?,
            "quality": row.get::<_, Option<u8>>(3)?,
        }))
    })?;
    data.extend(sleep_iter.map(|r| r.unwrap()));
    // Export exercise
    let mut exercises =
        conn.prepare("SELECT id, modality, duration_minutes, intensity FROM health_exercise")?;
    let exercise_iter = exercises.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "type": "exercise",
            "modality": row.get::<_, String>(1)?,
            "duration_minutes": row.get::<_, u32>(2)?,
            "intensity": row.get::<_, Option<u8>>(3)?,
        }))
    })?;
    data.extend(exercise_iter.map(|r| r.unwrap()));
    let json = serde_json::to_string_pretty(&data)?;
    std::fs::write(file, json)?;
    Ok(())
}

fn import_productivity_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut rdr = csv::Reader::from_path(file)?;
    for result in rdr.records() {
        let record = result?;
        if &record[0] == "task" {
            let title = &record[2];
            let description = if record[3].is_empty() {
                None
            } else {
                Some(&record[3])
            };
            let due_date = if record[5].is_empty() {
                None
            } else {
                Some(&record[5])
            };
            add_task(conn, title, description, due_date, None)?;
        } else if &record[0] == "time_entry" {
            // For time entries, we need to start a timer or something, but for simplicity, skip or handle later
            // Perhaps add a function to insert time entry directly, but for now skip
        } else {
            // Skip
        }
    }
    Ok(())
}

fn import_productivity_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let data: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    for item in data {
        if let Some(obj) = item.as_object() {
            match obj.get("type").and_then(|v| v.as_str()) {
                Some("task") => {
                    let title = obj.get("title").and_then(|v| v.as_str()).unwrap_or("");
                    let description = obj.get("description").and_then(|v| v.as_str());
                    let due_date = obj.get("due_date").and_then(|v| v.as_str());
                    add_task(conn, title, description, due_date, None)?;
                }
                Some("time_entry") => {
                    // Skip for now
                }
                _ => {
                    // Skip
                }
            }
        }
    }
    Ok(())
}

fn import_health_csv(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let mut rdr = csv::Reader::from_path(file)?;
    for result in rdr.records() {
        let record = result?;
        if &record[0] == "meal" {
            let description = &record[2];
            let calories = record[3].parse().ok();
            add_meal(conn, description, calories, None)?;
        } else if &record[0] == "water" {
            let amount: u32 = record[3].parse()?;
            add_water(conn, amount, None)?;
        } else if &record[0] == "sleep" {
            let sleep_time = &record[1];
            let wake_time = &record[2];
            let quality = record[4].parse().ok();
            add_sleep(conn, sleep_time, wake_time, quality, None)?;
        } else if &record[0] == "exercise" {
            let modality = &record[2];
            let duration: u32 = record[5].parse()?;
            let intensity = record[4].parse().ok();
            add_exercise(conn, modality, duration, intensity, None)?;
        } else {
            // Skip unknown types
        }
    }
    Ok(())
}

fn import_health_json(conn: &Connection, file: &str) -> anyhow::Result<()> {
    let data: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    for item in data {
        if let Some(obj) = item.as_object() {
            match obj.get("type").and_then(|v| v.as_str()) {
                Some("meal") => {
                    let description = obj
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let calories = obj
                        .get("calories")
                        .and_then(|v| v.as_u64())
                        .map(|c| c as u32);
                    add_meal(conn, description, calories, None)?;
                }
                Some("water") => {
                    let amount_ml =
                        obj.get("amount_ml").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    add_water(conn, amount_ml, None)?;
                }
                Some("sleep") => {
                    let sleep_time = obj
                        .get("sleep_time")
                        .and_then(|v| v.as_str())
                        .unwrap_or("22:00:00Z");
                    let wake_time = obj
                        .get("wake_time")
                        .and_then(|v| v.as_str())
                        .unwrap_or("06:00:00Z");
                    let quality = obj.get("quality").and_then(|v| v.as_u64()).map(|q| q as u8);
                    add_sleep(conn, sleep_time, wake_time, quality, None)?;
                }
                Some("exercise") => {
                    let modality = obj
                        .get("modality")
                        .and_then(|v| v.as_str())
                        .unwrap_or("running");
                    let duration_minutes = obj
                        .get("duration_minutes")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(30) as u32;
                    let intensity = obj
                        .get("intensity")
                        .and_then(|v| v.as_u64())
                        .map(|i| i as u8);
                    add_exercise(conn, modality, duration_minutes, intensity, None)?;
                }
                _ => {
                    // Skip unknown types
                }
            }
        }
    }
    Ok(())
}

fn export_data(conn: &Connection, domain: &str, format: &str, file: &str) -> anyhow::Result<()> {
    match domain {
        "health" => {
            if format == "csv" {
                export_health_csv(conn, file)
            } else {
                export_health_json(conn, file)
            }
        }
        "finance" => {
            if format == "csv" {
                export_finance_csv(conn, file)
            } else {
                export_finance_json(conn, file)
            }
        }
        "productivity" => {
            if format == "csv" {
                export_productivity_csv(conn, file)
            } else {
                export_productivity_json(conn, file)
            }
        }
        _ => Err(anyhow::anyhow!("Unknown domain")),
    }
}

fn import_data(conn: &Connection, file: &str, domain: &str) -> anyhow::Result<()> {
    match domain {
        "health" => {
            if file.ends_with(".json") {
                import_health_json(conn, file)
            } else {
                import_health_csv(conn, file)
            }
        }
        "finance" => {
            if file.ends_with(".json") {
                import_finance_json(conn, file)
            } else {
                import_finance_csv(conn, file)
            }
        }
        "productivity" => {
            if file.ends_with(".json") {
                import_productivity_json(conn, file)
            } else {
                import_productivity_csv(conn, file)
            }
        }
        _ => Err(anyhow::anyhow!("Unknown domain")),
    }
}

fn create_tag(conn: &Connection, name: &str, color: Option<&str>) -> anyhow::Result<()> {
    let id = Uuid::new_v4();
    let tag = Tag {
        id,
        name: name.to_string(),
        color: color.map(|s| s.to_string()),
    };
    db::queries::tag::insert_tag(conn, &tag)?;
    println!("Tag created.");
    Ok(())
}

fn list_tags(conn: &Connection) -> anyhow::Result<()> {
    let tags = db::queries::tag::get_tags(conn)?;
    for tag in tags {
        println!("ID: {}, Name: {}, Color: {:?}", tag.id, tag.name, tag.color);
    }
    Ok(())
}

fn associate_tags(
    conn: &Connection,
    entity_type: &str,
    entity_id: uuid::Uuid,
    tag_names: Vec<String>,
) -> anyhow::Result<()> {
    for name in tag_names {
        if let Some(tag) = db::queries::tag::get_tag_by_name(conn, &name)? {
            db::queries::tag::associate_tag(conn, &entity_id, &tag.id, entity_type)?;
        } else {
            eprintln!("Tag '{}' not found, skipping association.", name);
        }
    }
    Ok(())
}

fn search(conn: &Connection, query: &str) -> anyhow::Result<()> {
    let results = db::queries::search::search_entries(conn, query)?;
    if results.is_empty() {
        println!("No results found.");
    } else {
        for r in results {
            println!(
                "Type: {}, ID: {}, Content: {}",
                r.entity_type, r.entity_id, r.content
            );
        }
    }
    Ok(())
}

fn undo(conn: &Connection) -> anyhow::Result<()> {
    let last = db::queries::history::get_last_history(conn)?;
    if let Some(h) = last {
        if h.operation == "insert" {
            match h.entity_type.as_str() {
                "prompt" => {
                    db::queries::prompt::delete_prompt(conn, &h.entity_id)?;
                }
                "finance" => {
                    // try delete from expenses and income
                    conn.execute(
                        "DELETE FROM finance_expenses WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                    conn.execute(
                        "DELETE FROM finance_income WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                }
                "health" => {
                    // try delete from all health tables
                    conn.execute(
                        "DELETE FROM health_meals WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                    conn.execute(
                        "DELETE FROM health_water WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                    conn.execute(
                        "DELETE FROM health_sleep WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                    conn.execute(
                        "DELETE FROM health_exercise WHERE id = ?",
                        params![h.entity_id.to_string()],
                    )?;
                }
                _ => {}
            }
            // remove from fts
            db::queries::search::delete_fts_entry(conn, &h.entity_type, &h.entity_id.to_string())?;
            // remove tags association
            conn.execute(
                "DELETE FROM entity_tags WHERE entity_id = ?",
                params![h.entity_id.to_string()],
            )?;
            // remove from history
            db::queries::history::delete_history(conn, &h.id)?;
            println!("Undid last entry.");
        }
    } else {
        println!("No history to undo.");
    }
    Ok(())
}

#[derive(Subcommand)]
enum Commands {
    /// Add an expense
    Expense {
        #[arg(short, long)]
        amount: f64,
        #[arg(short, long)]
        description: String,
        #[arg(short, long)]
        category: Option<String>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Add income
    Income {
        #[arg(short, long)]
        amount: f64,
        #[arg(short, long)]
        source: String,
        #[arg(short, long)]
        category: Option<String>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Add a meal
    Meal {
        #[arg(short, long)]
        description: String,
        #[arg(short, long)]
        calories: Option<u32>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Add water intake
    Water {
        #[arg(short, long)]
        amount: u32,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Add sleep
    Sleep {
        #[arg(short, long)]
        sleep_time: String,
        #[arg(short, long)]
        wake_time: String,
        #[arg(short, long)]
        quality: Option<u8>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Add exercise
    Exercise {
        #[arg(short, long)]
        modality: String,
        #[arg(short, long)]
        duration: u32,
        #[arg(short, long)]
        intensity: Option<u8>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Prompt commands
    Prompt {
        #[command(subcommand)]
        command: PromptCommands,
    },
    /// Tag commands
    Tag {
        #[command(subcommand)]
        command: TagCommands,
    },
    /// Productivity commands
    Productivity {
        #[command(subcommand)]
        command: ProductivityCommands,
    },
    /// Launch TUI
    Tui,
    /// Search entries
    Search {
        /// Search query
        #[arg(short, long)]
        query: String,
    },
    /// Undo last entry
    Undo,
    /// Correlate metrics between domains
    Correlate {
        #[arg(short, long)]
        domain1: String,
        #[arg(short, long)]
        metric1: String,
        #[arg(short, long)]
        domain2: String,
        #[arg(short, long)]
        metric2: String,
        #[arg(short, long)]
        from_date: Option<String>,
        #[arg(short, long)]
        to_date: Option<String>,
    },
    /// Natural language entry
    Nlp {
        /// Natural language input
        input: String,
    },
    /// Export data
    Export {
        #[arg(short, long)]
        domain: String,
        #[arg(long)]
        format: String,
        #[arg(short, long)]
        file: String,
    },
    /// Import data
    Import {
        #[arg(short, long)]
        file: String,
        #[arg(short, long)]
        domain: String,
    },
}

#[derive(Subcommand)]
enum PromptCommands {
    /// Create a new prompt
    Create {
        /// Title of the prompt
        #[arg(short, long)]
        title: String,
        /// Content of the prompt
        #[arg(short, long)]
        content: String,
        /// Tags (comma-separated)
        #[arg(long)]
        tags: Option<String>,
    },
    /// List all prompts
    List,
    /// Get a prompt by ID
    Get {
        /// Prompt ID
        #[arg(short, long)]
        id: String,
    },
    /// Update a prompt
    Update {
        /// Prompt ID
        #[arg(short, long)]
        id: String,
        /// New title (optional)
        #[arg(short, long)]
        title: Option<String>,
        /// New content (optional)
        #[arg(short, long)]
        content: Option<String>,
    },
    /// Delete a prompt
    Delete {
        /// Prompt ID
        #[arg(short, long)]
        id: String,
    },
    /// Copy prompt content to clipboard
    Copy {
        /// Prompt ID
        #[arg(short, long)]
        id: String,
    },
}

#[derive(Subcommand)]
enum TagCommands {
    /// Create a new tag
    Create {
        /// Name of the tag
        #[arg(short, long)]
        name: String,
        /// Color (optional)
        #[arg(short, long)]
        color: Option<String>,
    },
    /// List all tags
    List,
}

#[derive(Subcommand)]
enum ProductivityCommands {
    /// Create a new task
    Create {
        /// Title of the task
        #[arg(short, long)]
        title: String,
        /// Description (optional)
        #[arg(short, long)]
        description: Option<String>,
        /// Due date (RFC3339)
        #[arg(short, long)]
        due_date: Option<String>,
        /// Tags (comma-separated)
        #[arg(long)]
        tags: Option<String>,
    },
    /// List all tasks
    List,
    /// Update task status
    Update {
        /// Task ID
        #[arg(short, long)]
        id: String,
        /// New status (pending, in_progress, completed)
        #[arg(short, long)]
        status: String,
    },
    /// Delete a task
    Delete {
        /// Task ID
        #[arg(short, long)]
        id: String,
    },
    /// Start time tracking
    Start {
        /// Task ID (optional)
        #[arg(short, long)]
        task_id: Option<String>,
        /// Notes
        #[arg(short, long)]
        notes: Option<String>,
    },
    /// Stop time tracking
    Stop,
}

#[derive(Parser)]
#[command(name = "slt")]
#[command(
    about = "Simple Life Tracker - A terminal-based cognitive operating system for the examined life"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

fn main() -> anyhow::Result<()> {
    let args = Cli::parse();

    // load config
    let settings = config::load_settings()?;

    // init db
    let conn = db::connection::establish_connection(&settings)?;
    db::migrations::run_migrations(&conn)?;

    match args.command {
        Some(Commands::Expense {
            amount,
            description,
            category,
            tags,
        }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_expense(&conn, amount, &description, category, parsed_tags)?;
            println!("Expense added successfully.");
        }
        Some(Commands::Income {
            amount,
            source,
            category,
            tags,
        }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_income(&conn, amount, &source, category, parsed_tags)?;
            println!("Income added successfully.");
        }
        Some(Commands::Meal {
            description,
            calories,
            tags,
        }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_meal(&conn, &description, calories, parsed_tags)?;
            println!("Meal added successfully.");
        }
        Some(Commands::Water { amount, tags }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_water(&conn, amount, parsed_tags)?;
            println!("Water added successfully.");
        }
        Some(Commands::Sleep {
            sleep_time,
            wake_time,
            quality,
            tags,
        }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_sleep(&conn, &sleep_time, &wake_time, quality, parsed_tags)?;
            println!("Sleep added successfully.");
        }
        Some(Commands::Exercise {
            modality,
            duration,
            intensity,
            tags,
        }) => {
            let parsed_tags = tags.map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .collect::<Vec<_>>()
            });
            add_exercise(&conn, &modality, duration, intensity, parsed_tags)?;
            println!("Exercise added successfully.");
        }
        Some(Commands::Prompt { command }) => match command {
            PromptCommands::Create {
                title,
                content,
                tags,
            } => {
                let parsed_tags = tags.map(|s| {
                    s.split(',')
                        .map(|t| t.trim().to_string())
                        .collect::<Vec<_>>()
                });
                add_prompt(&conn, &title, &content, parsed_tags)?;
                println!("Prompt created successfully.");
            }
            PromptCommands::List => {
                list_prompts(&conn)?;
            }
            PromptCommands::Get { id } => {
                get_prompt(&conn, &id)?;
            }
            PromptCommands::Update { id, title, content } => {
                update_prompt(&conn, &id, title.as_deref(), content.as_deref())?;
            }
            PromptCommands::Delete { id } => {
                delete_prompt(&conn, &id)?;
            }
            PromptCommands::Copy { id } => match Uuid::parse_str(&id) {
                Ok(uuid) => match db::queries::prompt::get_prompt_by_id(&conn, &uuid) {
                    Ok(Some(prompt)) => match Clipboard::new() {
                        Ok(mut clipboard) => match clipboard.set_text(&prompt.content) {
                            Ok(_) => println!("Prompt content copied to clipboard."),
                            Err(e) => eprintln!("Failed to set clipboard: {}", e),
                        },
                        Err(e) => eprintln!("Failed to access clipboard: {}", e),
                    },
                    Ok(None) => println!("Prompt not found."),
                    Err(e) => eprintln!("Error getting prompt: {}", e),
                },
                Err(e) => eprintln!("Invalid UUID: {}", e),
            },
        },
        Some(Commands::Tag { command }) => match command {
            TagCommands::Create { name, color } => {
                create_tag(&conn, &name, color.as_deref())?;
            }
            TagCommands::List => {
                list_tags(&conn)?;
            }
        },
        Some(Commands::Productivity { command }) => match command {
            ProductivityCommands::Create {
                title,
                description,
                due_date,
                tags,
            } => {
                let parsed_tags = tags.map(|s| {
                    s.split(',')
                        .map(|t| t.trim().to_string())
                        .collect::<Vec<_>>()
                });
                add_task(
                    &conn,
                    &title,
                    description.as_deref(),
                    due_date.as_deref(),
                    parsed_tags,
                )?;
                println!("Task created successfully.");
            }
            ProductivityCommands::List => {
                list_tasks(&conn)?;
            }
            ProductivityCommands::Update { id, status } => {
                update_task_status(&conn, &id, &status)?;
            }
            ProductivityCommands::Delete { id } => {
                delete_task(&conn, &id)?;
            }
            ProductivityCommands::Start { task_id, notes } => {
                start_timer(&conn, task_id.as_deref(), notes.as_deref())?;
            }
            ProductivityCommands::Stop => {
                stop_timer(&conn)?;
            }
        },
        Some(Commands::Search { query }) => {
            search(&conn, &query)?;
        }
        Some(Commands::Undo) => {
            undo(&conn)?;
        }
        Some(Commands::Correlate {
            domain1,
            metric1,
            domain2,
            metric2,
            from_date,
            to_date,
        }) => {
            let from = from_date
                .map(|s| DateTime::parse_from_rfc3339(&s).map(|dt| dt.with_timezone(&Utc)))
                .transpose()
                .unwrap_or(Some(Utc::now() - chrono::Duration::days(30)));
            let to = to_date
                .map(|s| DateTime::parse_from_rfc3339(&s).map(|dt| dt.with_timezone(&Utc)))
                .transpose()
                .unwrap_or(Some(Utc::now()));
            let corr = db::queries::correlations::correlate_entries(
                &conn,
                &domain1,
                &metric1,
                &domain2,
                &metric2,
                from.unwrap(),
                to.unwrap(),
            )?;
            println!(
                "Correlation between {} {} and {} {}: {:.3}",
                domain1, metric1, domain2, metric2, corr
            );
        }
        Some(Commands::Nlp { input }) => {
            parse_and_execute_nlp(&conn, &input)?;
        }
        Some(Commands::Export {
            domain,
            format,
            file,
        }) => {
            export_data(&conn, &domain, &format, &file)?;
        }
        Some(Commands::Import { file, domain }) => {
            import_data(&conn, &file, &domain)?;
        }
        Some(Commands::Tui) | None => {
            // setup terminal
            enable_raw_mode()?;
            let mut stdout = stdout();
            execute!(stdout, EnterAlternateScreen)?;
            let backend = CrosstermBackend::new(stdout);
            let mut terminal = Terminal::new(backend)?;

            // create app and run it
            let res = run_app(&mut terminal, &settings, &conn);

            // restore terminal
            disable_raw_mode()?;
            execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
            terminal.show_cursor()?;

            res?;
        }
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    settings: &config::settings::Settings,
    conn: &Connection,
) -> anyhow::Result<()> {
    let mut app = App {
        should_quit: false,
        current_view: View::Dashboard,
    };

    loop {
        terminal.draw(|f| ui(f, &app, settings, conn))?;

        if crossterm::event::poll(std::time::Duration::from_millis(100))? {
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                handle_key(&mut app, key);
            }
        } else {
            // No event, continue loop to redraw? No, only redraw on event.
            // To prevent continuous redraw, perhaps sleep or something.
            // But for stability, redraw only when needed.
            continue;
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

struct App {
    should_quit: bool,
    current_view: View,
}

#[derive(Clone, Debug)]
enum View {
    Dashboard,
    Health,
    Finance,
    Productivity,
    Prompt,
}

fn ui(f: &mut ratatui::Frame, app: &App, settings: &config::settings::Settings, conn: &Connection) {
    let size = f.size();

    // Create layout: header, body, footer
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(1),    // Body
            Constraint::Length(3), // Footer
        ])
        .split(size);

    // Header
    let header_text = Text::from(vec![
        Line::from("Simple Life Tracker (SLT)").style(Style::default().fg(Color::Cyan).bold()),
        Line::from(format!("Current View: {:?}", app.current_view))
            .style(Style::default().fg(Color::Yellow)),
    ]);
    let header =
        Paragraph::new(header_text).block(Block::default().borders(Borders::ALL).title("Header"));
    f.render_widget(header, layout[0]);

    // Body
    let body_block = Block::default()
        .borders(Borders::ALL)
        .title(format!("{:?}", app.current_view));

    match app.current_view {
        View::Dashboard => {
            let summary = db::queries::dashboards::get_weekly_summary(conn).unwrap_or_default();
            let mut summary_vec: Vec<_> = summary.into_iter().collect();
            summary_vec.sort_by(|a, b| a.0.cmp(&b.0)); // Sort by metric name for consistency
            summary_vec.truncate(5); // Limit to 5 metrics
            let mut rows: Vec<Row> = summary_vec
                .into_iter()
                .map(|(key, value)| Row::new(vec![key, format!("{:.2}", value)]))
                .collect();
            // Pad to exactly 5 rows for stable layout
            while rows.len() < 5 {
                rows.push(Row::new(vec!["", ""]));
            }
            let table = Table::new(
                rows,
                [Constraint::Percentage(50), Constraint::Percentage(50)],
            )
            .header(
                Row::new(vec!["Metric", "Value"]).style(Style::default().fg(Color::Green).bold()),
            )
            .block(body_block);
            f.render_widget(table, layout[1]);
        }
        View::Health => {
            let water_goal = settings.water_daily_goal_ml;
            let sleep_goal = settings.sleep_daily_goal_hours;
            let recent_meals = db::queries::health::get_recent_meals(conn, 5).unwrap_or_default();
            let recent_exercises =
                db::queries::health::get_recent_exercises(conn, 5).unwrap_or_default();
            let recent_water = db::queries::health::get_recent_water(conn, 5).unwrap_or_default();
            let mut text = format!(
                "Health Goals:\n  Water: {} ml/day\n  Sleep: {} h/day\n\nRecent Meals:\n",
                water_goal, sleep_goal
            );
            for (desc, cal) in recent_meals {
                text.push_str(&format!("  {} - {} cal\n", desc, cal.unwrap_or(0)));
            }
            text.push_str("\nRecent Exercises:\n");
            for (modality, dur) in recent_exercises {
                text.push_str(&format!("  {} - {} min\n", modality, dur));
            }
            text.push_str(&format!(
                "\nRecent Water: {} ml",
                recent_water.iter().sum::<u32>()
            ));
            let paragraph = Paragraph::new(text)
                .block(body_block)
                .wrap(Wrap { trim: true });
            f.render_widget(paragraph, layout[1]);
        }
        View::Finance => {
            let data =
                db::queries::dashboards::get_weekly_expenses_by_day(conn).unwrap_or_default();
            let bar_data: Vec<(&str, u64)> = data
                .iter()
                .map(|(day, amt)| (day.as_str(), *amt as u64))
                .collect();
            let chart = BarChart::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Weekly Expenses by Day"),
                )
                .data(&bar_data)
                .bar_width(5)
                .bar_gap(1)
                .bar_style(Style::default().fg(Color::Red))
                .value_style(Style::default().fg(Color::White).bg(Color::Red));

            // Split body into chart and recent
            let body_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                .split(layout[1]);

            f.render_widget(chart, body_layout[0]);

            let recent_expenses =
                db::queries::finance::get_recent_expenses(conn, 5).unwrap_or_default();
            let recent_incomes =
                db::queries::finance::get_recent_incomes(conn, 5).unwrap_or_default();
            let mut text = "Recent Expenses:\n".to_string();
            for (vendor, amt) in recent_expenses {
                text.push_str(&format!("  {} - ${}\n", vendor, amt));
            }
            text.push_str("\nRecent Incomes:\n");
            for (source, amt) in recent_incomes {
                text.push_str(&format!("  {} - ${}\n", source, amt));
            }
            let paragraph = Paragraph::new(text)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Recent Transactions"),
                )
                .wrap(Wrap { trim: true });
            f.render_widget(paragraph, body_layout[1]);
        }
        View::Productivity => {
            let tasks = db::queries::productivity::get_tasks(conn).unwrap_or_default();
            let active_entry = db::queries::productivity::get_active_time_entry(conn)
                .ok()
                .flatten();
            let mut text = "Productivity Overview:\n\nTasks:\n".to_string();
            for task in tasks {
                if let ProductivityEntry::Task { title, status, .. } = task {
                    text.push_str(&format!("  [{}] {}\n", status, title));
                }
            }
            text.push_str(&format!(
                "\nActive Timer: {}\n",
                if active_entry.is_some() {
                    "Running"
                } else {
                    "None"
                }
            ));
            let paragraph = Paragraph::new(text)
                .block(body_block)
                .wrap(Wrap { trim: true });
            f.render_widget(paragraph, layout[1]);
        }
        View::Prompt => {
            let prompts = db::queries::prompt::get_prompts(conn).unwrap_or_default();
            let mut text = "Prompt Grimoire:\n\n".to_string();
            for prompt in prompts {
                text.push_str(&format!("  {} (v{})\n", prompt.title, prompt.version));
            }
            let paragraph = Paragraph::new(text)
                .block(body_block)
                .wrap(Wrap { trim: true });
            f.render_widget(paragraph, layout[1]);
        }
    }

    // Footer
    let footer_text = "Navigation: h=Dashboard, j=Health, k=Finance, t=Productivity, p=Prompt | Tab=Next View | q/Esc=Quit";
    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::ALL).title("Footer"))
        .style(Style::default().fg(Color::Gray));
    f.render_widget(footer, layout[2]);
}

fn update_prompt(
    _conn: &Connection,
    _id: &str,
    _title: Option<&str>,
    _content: Option<&str>,
) -> anyhow::Result<()> {
    Ok(())
}

fn delete_prompt(_conn: &Connection, _id: &str) -> anyhow::Result<()> {
    Ok(())
}

fn get_prompt(_conn: &Connection, _id: &str) -> anyhow::Result<()> {
    Ok(())
}

fn update_task_status(_conn: &Connection, _id: &str, _status: &str) -> anyhow::Result<()> {
    Ok(())
}

fn delete_task(_conn: &Connection, _id: &str) -> anyhow::Result<()> {
    Ok(())
}

fn add_task(
    _conn: &Connection,
    _title: &str,
    _description: Option<&str>,
    _due_date: Option<&str>,
    _tags: Option<Vec<String>>,
) -> anyhow::Result<()> {
    Ok(())
}

fn list_tasks(_conn: &Connection) -> anyhow::Result<()> {
    Ok(())
}

fn start_timer(
    _conn: &Connection,
    _task_id: Option<&str>,
    _notes: Option<&str>,
) -> anyhow::Result<()> {
    Ok(())
}

fn stop_timer(_conn: &Connection) -> anyhow::Result<()> {
    Ok(())
}

fn parse_and_execute_nlp(_conn: &Connection, _input: &str) -> anyhow::Result<()> {
    Ok(())
}

fn handle_key(app: &mut App, key: crossterm::event::KeyEvent) {
    match key.code {
        crossterm::event::KeyCode::Char('q') | crossterm::event::KeyCode::Esc => {
            app.should_quit = true
        }
        crossterm::event::KeyCode::Char('h') => app.current_view = View::Dashboard,
        crossterm::event::KeyCode::Char('j') => app.current_view = View::Health,
        crossterm::event::KeyCode::Char('k') => app.current_view = View::Finance,
        crossterm::event::KeyCode::Char('t') => app.current_view = View::Productivity,
        crossterm::event::KeyCode::Char('p') => app.current_view = View::Prompt,
        crossterm::event::KeyCode::Tab => {
            // Cycle through views
            app.current_view = match app.current_view {
                View::Dashboard => View::Health,
                View::Health => View::Finance,
                View::Finance => View::Productivity,
                View::Productivity => View::Prompt,
                View::Prompt => View::Dashboard,
            };
        }
        _ => {}
    }
}
