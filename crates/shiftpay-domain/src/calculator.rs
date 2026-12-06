use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::money::round_money;
use crate::shift::{RateSnapshot, ShiftRecord};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarningsBreakdown {
    pub worked_seconds: i64,
    pub unpaid_break_seconds: i64,
    pub paid_break_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub regular_pay: Decimal,
    pub overtime_pay: Decimal,
    pub total_pay: Decimal,
}

const SECONDS_PER_HOUR: i64 = 3600;

/// Computes exact decimal earnings for a ShiftRecord at `now_utc`.
/// Uses `RateSnapshot` captured on the shift so historical earnings remain immutable.
pub fn calculate_shift_earnings(shift: &ShiftRecord, now_utc: DateTime<Utc>) -> EarningsBreakdown {
    let durations = shift.compute_durations(now_utc);
    calculate_earnings_from_seconds(
        durations.net_worked_seconds,
        durations.unpaid_break_seconds,
        durations.paid_break_seconds,
        &shift.rate_snapshot,
    )
}

/// Core exact decimal pay calculator from net worked seconds and a `RateSnapshot`.
pub fn calculate_earnings_from_seconds(
    worked_seconds: i64,
    unpaid_break_seconds: i64,
    paid_break_seconds: i64,
    rate: &RateSnapshot,
) -> EarningsBreakdown {
    let worked_seconds = worked_seconds.max(0);
    let secs_per_hour_dec = Decimal::from(SECONDS_PER_HOUR);

    let regular_threshold_secs_dec = rate.regular_daily_hours * secs_per_hour_dec;
    let regular_threshold_secs = regular_threshold_secs_dec
        .round()
        .to_string()
        .parse::<i64>()
        .unwrap_or(8 * SECONDS_PER_HOUR)
        .max(0);

    let regular_seconds = worked_seconds.min(regular_threshold_secs);
    let overtime_seconds = (worked_seconds - regular_seconds).max(0);

    let regular_hours = Decimal::from(regular_seconds) / secs_per_hour_dec;
    let overtime_hours = Decimal::from(overtime_seconds) / secs_per_hour_dec;

    let regular_pay = round_money(regular_hours * rate.hourly_rate, &rate.currency);
    let overtime_pay = round_money(
        overtime_hours * rate.hourly_rate * rate.overtime_multiplier,
        &rate.currency,
    );
    let total_pay = round_money(regular_pay + overtime_pay, &rate.currency);

    EarningsBreakdown {
        worked_seconds,
        unpaid_break_seconds,
        paid_break_seconds,
        regular_seconds,
        overtime_seconds,
        regular_pay,
        overtime_pay,
        total_pay,
    }
}
