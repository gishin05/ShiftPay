use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaycheckPayout {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub profile_name: String,
    pub currency_code: String,
    pub currency_symbol: String,
    pub period_label: String,
    pub filter_preset: String,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub note: String,
    pub shift_count: u32,
    pub net_worked_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub regular_pay: Decimal,
    pub overtime_pay: Decimal,
    pub total_pay: Decimal,
    pub paid_at_utc: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
