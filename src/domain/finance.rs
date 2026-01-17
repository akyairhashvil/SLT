use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::common::{Tag, Timestamp};

pub type EntityId = Uuid;

#[derive(Debug, Clone)]
pub struct Money {
    pub amount: Decimal,
    pub currency: Currency,
}

#[derive(Debug, Clone)]
pub enum Currency {
    USD,
    EUR,
    GBP,
    // Add more as needed
}

impl Default for Currency {
    fn default() -> Self {
        Currency::USD
    }
}

#[derive(Debug, Clone)]
pub struct Category {
    pub id: EntityId,
    pub name: String,
    pub parent_id: Option<EntityId>,
    pub budget_monthly: Option<Money>,
}

#[derive(Debug, Clone)]
pub enum FinanceEntry {
    Expense {
        id: EntityId,
        timestamp: Timestamp,
        amount: Money,
        category_id: Option<EntityId>,
        vendor: Option<String>,
        notes: Option<String>,
        is_tax_relevant: bool,
        tags: Vec<Tag>,
    },
    Income {
        id: EntityId,
        timestamp: Timestamp,
        amount: Money,
        source: String,
        category_id: Option<EntityId>,
        notes: Option<String>,
        tags: Vec<Tag>,
    },
}
