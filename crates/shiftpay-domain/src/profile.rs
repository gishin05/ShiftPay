use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{DomainError, DomainResult};
use crate::money::CurrencyConfig;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkProfile {
    pub id: Uuid,
    pub name: String,
    pub role_title: String,
    pub currency: CurrencyConfig,
    pub hourly_rate: Decimal,
    pub regular_daily_hours: Decimal,
    pub overtime_multiplier: Decimal,
    pub default_unpaid_break_mins: u32,
    pub accent_tag: String,
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewWorkProfileParams {
    pub name: String,
    pub role_title: String,
    pub currency: CurrencyConfig,
    pub hourly_rate: Decimal,
    pub regular_daily_hours: Decimal,
    pub overtime_multiplier: Decimal,
    pub default_unpaid_break_mins: u32,
    pub accent_tag: String,
    pub now_utc: DateTime<Utc>,
}

impl WorkProfile {
    pub fn create(params: NewWorkProfileParams) -> DomainResult<Self> {
        let name = params.name.trim().to_string();
        if name.is_empty() || name.len() > 60 {
            return Err(DomainError::Validation(
                "Profile name must be 1 to 60 characters".into(),
            ));
        }

        if params.hourly_rate <= Decimal::ZERO {
            return Err(DomainError::Validation(
                "Hourly rate must be greater than zero".into(),
            ));
        }

        let twenty_four = Decimal::from(24);
        if params.regular_daily_hours <= Decimal::ZERO || params.regular_daily_hours > twenty_four {
            return Err(DomainError::Validation(
                "Regular daily hours must be between 0 and 24".into(),
            ));
        }

        if params.overtime_multiplier < Decimal::ONE {
            return Err(DomainError::Validation(
                "Overtime multiplier must be at least 1.0".into(),
            ));
        }

        if params.default_unpaid_break_mins > 720 {
            return Err(DomainError::Validation(
                "Default unpaid break cannot exceed 720 minutes".into(),
            ));
        }

        let accent_tag = if params.accent_tag.trim().is_empty() {
            "sun".to_string()
        } else {
            params.accent_tag.trim().to_string()
        };

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            role_title: params.role_title.trim().to_string(),
            currency: params.currency,
            hourly_rate: params.hourly_rate,
            regular_daily_hours: params.regular_daily_hours,
            overtime_multiplier: params.overtime_multiplier,
            default_unpaid_break_mins: params.default_unpaid_break_mins,
            accent_tag,
            is_archived: false,
            created_at: params.now_utc,
            updated_at: params.now_utc,
        })
    }
}
