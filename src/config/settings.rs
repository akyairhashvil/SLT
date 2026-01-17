use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub database_path: Option<String>,
    pub day_start_hour: u8,
    pub water_daily_goal_ml: u32,
    pub sleep_daily_goal_hours: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            database_path: None, // use default
            day_start_hour: 6,
            water_daily_goal_ml: 2000,
            sleep_daily_goal_hours: 8.0,
        }
    }
}
