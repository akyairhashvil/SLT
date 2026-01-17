use chrono::{Datelike, Duration, Utc};
use rusqlite::params;
use std::collections::HashMap;

pub fn get_weekly_summary(conn: &rusqlite::Connection) -> anyhow::Result<HashMap<String, f64>> {
    let now = Utc::now();
    let week_ago = now - Duration::days(7);

    let mut summary = HashMap::new();

    // Total expenses this week
    let total_expenses: f64 = conn.query_row(
        "SELECT COALESCE(SUM(amount), 0.0) FROM finance_expenses WHERE timestamp_utc >= ?",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("total_expenses".to_string(), total_expenses);

    // Total income this week
    let total_income: f64 = conn.query_row(
        "SELECT COALESCE(SUM(amount), 0.0) FROM finance_incomes WHERE timestamp_utc >= ?",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("total_income".to_string(), total_income);

    // Average sleep quality this week
    let avg_sleep_quality: f64 = conn.query_row(
        "SELECT COALESCE(AVG(quality), 0.0) FROM health_sleep WHERE sleep_time_utc >= ? AND quality IS NOT NULL",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("avg_sleep_quality".to_string(), avg_sleep_quality);

    // Total exercise minutes this week
    let total_exercise: f64 = conn.query_row(
        "SELECT COALESCE(SUM(duration_minutes), 0.0) FROM health_exercise WHERE timestamp_utc >= ?",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("total_exercise_minutes".to_string(), total_exercise);

    // Total water this week
    let total_water: f64 = conn.query_row(
        "SELECT COALESCE(SUM(amount_ml), 0.0) FROM health_water WHERE timestamp_utc >= ?",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("total_water_ml".to_string(), total_water);

    // Average meal calories this week
    let avg_meal_calories: f64 = conn.query_row(
        "SELECT COALESCE(AVG(calories), 0.0) FROM health_meals WHERE timestamp_utc >= ? AND calories IS NOT NULL",
        params![week_ago.to_rfc3339()],
        |row| row.get(0),
    )?;
    summary.insert("avg_meal_calories".to_string(), avg_meal_calories);

    // Predicted sleep quality next week
    let predicted_sleep = predict_sleep_quality_next_week(conn)?;
    summary.insert(
        "predicted_sleep_quality_next_week".to_string(),
        predicted_sleep,
    );

    Ok(summary)
}

pub fn get_weekly_expenses_by_day(
    conn: &rusqlite::Connection,
) -> anyhow::Result<Vec<(String, f64)>> {
    let now = Utc::now();
    let week_ago = now - Duration::days(7);

    let mut stmt = conn.prepare(
        "SELECT DATE(timestamp_utc), SUM(amount) FROM finance_expenses WHERE timestamp_utc >= ? GROUP BY DATE(timestamp_utc) ORDER BY DATE(timestamp_utc)",
    )?;
    let rows = stmt.query_map(params![week_ago.to_rfc3339()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
    })?;
    let mut data = Vec::new();
    for row in rows {
        let (date, amount) = row?;
        // Format date to day name or short
        let dt = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;
        let weekday = dt.format("%a").to_string(); // Mon, Tue, etc.
        data.push((weekday, amount));
    }
    Ok(data)
}

pub fn predict_sleep_quality_next_week(conn: &rusqlite::Connection) -> anyhow::Result<f64> {
    let now = Utc::now();
    let two_weeks_ago = now - Duration::days(14);

    let mut stmt = conn.prepare(
        "SELECT sleep_time_utc, quality FROM health_sleep WHERE sleep_time_utc >= ? AND quality IS NOT NULL ORDER BY sleep_time_utc",
    )?;
    let rows = stmt.query_map(params![two_weeks_ago.to_rfc3339()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, u8>(1)?))
    })?;
    let mut data: Vec<(i64, f64)> = Vec::new();
    for row in rows {
        let (timestamp, quality) = row?;
        let dt = chrono::DateTime::parse_from_rfc3339(&timestamp)?.with_timezone(&Utc);
        let days_since = (now - dt).num_days() as i64;
        data.push((days_since, quality as f64));
    }
    if data.is_empty() {
        return Ok(0.0);
    }
    // Simple linear regression
    let n = data.len() as f64;
    let sum_x: f64 = data.iter().map(|(x, _)| *x as f64).sum();
    let sum_y: f64 = data.iter().map(|(_, y)| *y).sum();
    let sum_xy: f64 = data.iter().map(|(x, y)| *x as f64 * *y).sum();
    let sum_x2: f64 = data.iter().map(|(x, _)| (*x as f64).powi(2)).sum();

    let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x.powi(2));
    let intercept = (sum_y - slope * sum_x) / n;

    // Predict for next week, say 7 days from now
    let next_days = 7.0;
    let prediction = intercept + slope * (sum_x / n + next_days); // average x + 7
    Ok(prediction.max(0.0).min(5.0)) // clamp to 0-5
}

pub fn get_trends_by_tag(
    conn: &rusqlite::Connection,
    tag_name: &str,
) -> anyhow::Result<HashMap<String, f64>> {
    // For a given tag, get weekly aggregates
    // This is simplified; in reality, might need to join with entity_tags
    // For now, assume tag is associated, but since queries are complex, perhaps skip for now or add later.
    // Placeholder
    Ok(HashMap::new())
}
