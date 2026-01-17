use chrono::{DateTime, Utc};
use rusqlite::params;

pub fn correlate_entries(
    conn: &rusqlite::Connection,
    domain1: &str,
    metric1: &str,
    domain2: &str,
    metric2: &str,
    from_date: DateTime<Utc>,
    to_date: DateTime<Utc>,
) -> anyhow::Result<f64> {
    let data1 = fetch_metric_values(conn, domain1, metric1, from_date, to_date)?;
    let data2 = fetch_metric_values(conn, domain2, metric2, from_date, to_date)?;

    if data1.is_empty() || data2.is_empty() {
        return Ok(0.0); // No correlation if no data
    }

    Ok(pearson_correlation(&data1, &data2))
}

fn fetch_metric_values(
    conn: &rusqlite::Connection,
    domain: &str,
    metric: &str,
    from_date: DateTime<Utc>,
    to_date: DateTime<Utc>,
) -> anyhow::Result<Vec<f64>> {
    match domain {
        "health" => fetch_health_metric(conn, metric, from_date, to_date),
        "finance" => fetch_finance_metric(conn, metric, from_date, to_date),
        _ => Err(anyhow::anyhow!("Unsupported domain: {}", domain)),
    }
}

fn fetch_health_metric(
    conn: &rusqlite::Connection,
    metric: &str,
    from_date: DateTime<Utc>,
    to_date: DateTime<Utc>,
) -> anyhow::Result<Vec<f64>> {
    match metric {
        "sleep_quality" => {
            let mut stmt = conn.prepare(
                "SELECT quality FROM health_sleep WHERE sleep_time_utc >= ? AND sleep_time_utc <= ? AND quality IS NOT NULL",
            )?;
            let rows = stmt.query_map(
                params![from_date.to_rfc3339(), to_date.to_rfc3339()],
                |row| row.get::<_, Option<u8>>(0),
            )?;
            Ok(rows
                .filter_map(|r| r.ok().flatten().map(|v| v as f64))
                .collect())
        }
        "exercise_duration" => {
            let mut stmt = conn.prepare(
                "SELECT duration_minutes FROM health_exercise WHERE timestamp_utc >= ? AND timestamp_utc <= ?",
            )?;
            let rows = stmt.query_map(
                params![from_date.to_rfc3339(), to_date.to_rfc3339()],
                |row| row.get::<_, u32>(0),
            )?;
            Ok(rows
                .map(|r| r.map(|v| v as f64))
                .collect::<Result<_, _>>()?)
        }
        "water_amount" => {
            let mut stmt = conn.prepare(
                "SELECT amount_ml FROM health_water WHERE timestamp_utc >= ? AND timestamp_utc <= ?",
            )?;
            let rows = stmt.query_map(
                params![from_date.to_rfc3339(), to_date.to_rfc3339()],
                |row| row.get::<_, u32>(0),
            )?;
            Ok(rows
                .map(|r| r.map(|v| v as f64))
                .collect::<Result<_, _>>()?)
        }
        "meal_calories" => {
            let mut stmt = conn.prepare(
                "SELECT calories FROM health_meals WHERE timestamp_utc >= ? AND timestamp_utc <= ? AND calories IS NOT NULL",
            )?;
            let rows = stmt.query_map(
                params![from_date.to_rfc3339(), to_date.to_rfc3339()],
                |row| row.get::<_, Option<u32>>(0),
            )?;
            Ok(rows
                .filter_map(|r| r.ok().flatten().map(|v| v as f64))
                .collect())
        }
        _ => Err(anyhow::anyhow!("Unsupported health metric: {}", metric)),
    }
}

fn fetch_finance_metric(
    conn: &rusqlite::Connection,
    metric: &str,
    from_date: DateTime<Utc>,
    to_date: DateTime<Utc>,
) -> anyhow::Result<Vec<f64>> {
    match metric {
        "amount" => {
            let mut stmt = conn.prepare(
                "SELECT amount FROM finance_expenses WHERE timestamp_utc >= ? AND timestamp_utc <= ? UNION ALL SELECT amount FROM finance_incomes WHERE timestamp_utc >= ? AND timestamp_utc <= ?",
            )?;
            let rows = stmt.query_map(
                params![
                    from_date.to_rfc3339(),
                    to_date.to_rfc3339(),
                    from_date.to_rfc3339(),
                    to_date.to_rfc3339()
                ],
                |row| row.get::<_, f64>(0),
            )?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
        _ => Err(anyhow::anyhow!("Unsupported finance metric: {}", metric)),
    }
}

fn pearson_correlation(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.is_empty() {
        return 0.0;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let mut numerator = 0.0;
    let mut sum_sq_x = 0.0;
    let mut sum_sq_y = 0.0;
    for (&xi, &yi) in x.iter().zip(y.iter()) {
        let dx = xi - mean_x;
        let dy = yi - mean_y;
        numerator += dx * dy;
        sum_sq_x += dx * dx;
        sum_sq_y += dy * dy;
    }
    let denominator = (sum_sq_x * sum_sq_y).sqrt();
    if denominator == 0.0 {
        0.0
    } else {
        numerator / denominator
    }
}
