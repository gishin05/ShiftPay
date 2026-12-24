use chrono::{DateTime, Duration, FixedOffset, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{DomainError, DomainResult};
use crate::money::CurrencyConfig;
use crate::profile::WorkProfile;

pub const MAX_SHIFT_SECONDS: i64 = 36 * 3600;

/// Immutable snapshot of rate rules captured at clock-in so historical earnings
/// never change when a user edits a WorkProfile later (Rule 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RateSnapshot {
    pub hourly_rate: Decimal,
    pub currency: CurrencyConfig,
    pub regular_daily_hours: Decimal,
    pub overtime_multiplier: Decimal,
}

impl From<&WorkProfile> for RateSnapshot {
    fn from(profile: &WorkProfile) -> Self {
        Self {
            hourly_rate: profile.hourly_rate,
            currency: profile.currency.clone(),
            regular_daily_hours: profile.regular_daily_hours,
            overtime_multiplier: profile.overtime_multiplier,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EntrySource {
    #[default]
    Live,
    Manual,
}

impl EntrySource {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntrySource::Live => "live",
            EntrySource::Manual => "manual",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "manual" => EntrySource::Manual,
            _ => EntrySource::Live,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftBreak {
    pub id: Uuid,
    pub shift_id: Uuid,
    pub start_utc: DateTime<Utc>,
    pub end_utc: Option<DateTime<Utc>>,
    pub is_paid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShiftStatus {
    Active,
    OnBreak,
    Completed,
}

impl ShiftStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShiftStatus::Active => "active",
            ShiftStatus::OnBreak => "on_break",
            ShiftStatus::Completed => "completed",
        }
    }

    pub fn parse(s: &str) -> DomainResult<Self> {
        match s {
            "active" => Ok(ShiftStatus::Active),
            "on_break" => Ok(ShiftStatus::OnBreak),
            "completed" => Ok(ShiftStatus::Completed),
            other => Err(DomainError::Validation(format!(
                "Unknown shift status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurationSummary {
    pub gross_seconds: i64,
    pub unpaid_break_seconds: i64,
    pub paid_break_seconds: i64,
    pub active_break_seconds: i64,
    pub net_worked_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftRecord {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub profile_name_snapshot: String,
    pub clock_in_utc: DateTime<Utc>,
    pub clock_out_utc: Option<DateTime<Utc>>,
    pub timezone_offset_mins: i32,
    pub status: ShiftStatus,
    pub rate_snapshot: RateSnapshot,
    pub breaks: Vec<ShiftBreak>,
    pub notes: String,
    #[serde(default)]
    pub entry_source: EntrySource,
    #[serde(default)]
    pub is_corrected: bool,
    #[serde(default)]
    pub last_correction_reason: String,
    #[serde(default)]
    pub corrected_at_utc: Option<DateTime<Utc>>,
    #[serde(default)]
    pub payout_id: Option<Uuid>,
    #[serde(default)]
    pub paid_at_utc: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ShiftRecord {
    pub fn clock_in(
        profile: &WorkProfile,
        now_utc: DateTime<Utc>,
        timezone_offset_mins: i32,
        notes: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            profile_id: profile.id,
            profile_name_snapshot: profile.name.clone(),
            clock_in_utc: now_utc,
            clock_out_utc: None,
            timezone_offset_mins,
            status: ShiftStatus::Active,
            rate_snapshot: RateSnapshot::from(profile),
            breaks: Vec::new(),
            notes: notes.trim().to_string(),
            entry_source: EntrySource::Live,
            is_corrected: false,
            last_correction_reason: String::new(),
            corrected_at_utc: None,
            payout_id: None,
            paid_at_utc: None,
            created_at: now_utc,
            updated_at: now_utc,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_manual(
        profile: &WorkProfile,
        clock_in_utc: DateTime<Utc>,
        clock_out_utc: DateTime<Utc>,
        timezone_offset_mins: i32,
        unpaid_break_mins: u32,
        paid_break_mins: u32,
        notes: String,
        reason: String,
        now_utc: DateTime<Utc>,
    ) -> DomainResult<Self> {
        validate_shift_window(clock_in_utc, clock_out_utc, unpaid_break_mins, paid_break_mins)?;
        let shift_id = Uuid::new_v4();
        let breaks = synthesize_breaks(shift_id, clock_in_utc, unpaid_break_mins, paid_break_mins);

        Ok(Self {
            id: shift_id,
            profile_id: profile.id,
            profile_name_snapshot: profile.name.clone(),
            clock_in_utc,
            clock_out_utc: Some(clock_out_utc),
            timezone_offset_mins,
            status: ShiftStatus::Completed,
            rate_snapshot: RateSnapshot::from(profile),
            breaks,
            notes: notes.trim().to_string(),
            entry_source: EntrySource::Manual,
            is_corrected: false,
            last_correction_reason: reason.trim().to_string(),
            corrected_at_utc: None,
            payout_id: None,
            paid_at_utc: None,
            created_at: now_utc,
            updated_at: now_utc,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_correction(
        &mut self,
        clock_in_utc: DateTime<Utc>,
        clock_out_utc: DateTime<Utc>,
        unpaid_break_mins: u32,
        paid_break_mins: u32,
        notes: String,
        reason: String,
        now_utc: DateTime<Utc>,
    ) -> DomainResult<()> {
        if self.status != ShiftStatus::Completed {
            return Err(DomainError::InvalidState(
                "Only completed shifts can be corrected".into(),
            ));
        }
        if self.is_paid() {
            return Err(DomainError::InvalidState(
                "Paid shifts are locked. Unmark the paycheck as paid in Paid History before editing.".into(),
            ));
        }
        validate_shift_window(clock_in_utc, clock_out_utc, unpaid_break_mins, paid_break_mins)?;

        let existing = self.compute_durations(now_utc);
        let existing_unpaid_mins = existing.unpaid_break_seconds / 60;
        let existing_paid_mins = existing.paid_break_seconds / 60;
        let all_fit = self.breaks.iter().all(|b| {
            b.start_utc >= clock_in_utc && b.end_utc.is_some_and(|e| e <= clock_out_utc)
        });

        if !(all_fit
            && existing_unpaid_mins == i64::from(unpaid_break_mins)
            && existing_paid_mins == i64::from(paid_break_mins))
        {
            self.breaks = synthesize_breaks(self.id, clock_in_utc, unpaid_break_mins, paid_break_mins);
        }

        // Preserve self.rate_snapshot immutably (Rule 8).
        self.clock_in_utc = clock_in_utc;
        self.clock_out_utc = Some(clock_out_utc);
        self.notes = notes.trim().to_string();
        self.is_corrected = true;
        self.last_correction_reason = reason.trim().to_string();
        self.corrected_at_utc = Some(now_utc);
        self.updated_at = now_utc;
        Ok(())
    }

    pub fn is_paid(&self) -> bool {
        self.payout_id.is_some()
    }

    pub fn mark_paid(&mut self, payout_id: Uuid, paid_at_utc: DateTime<Utc>) -> DomainResult<()> {
        if self.status != ShiftStatus::Completed {
            return Err(DomainError::InvalidState(
                "Only completed shifts can be marked as paid".into(),
            ));
        }
        if self.is_paid() {
            return Err(DomainError::InvalidState(
                "Shift is already marked as paid".into(),
            ));
        }
        self.payout_id = Some(payout_id);
        self.paid_at_utc = Some(paid_at_utc);
        self.updated_at = paid_at_utc;
        Ok(())
    }

    pub fn unmark_paid(&mut self, now_utc: DateTime<Utc>) {
        self.payout_id = None;
        self.paid_at_utc = None;
        self.updated_at = now_utc;
    }

    pub fn is_overnight(&self, now_utc: DateTime<Utc>) -> bool {
        let clamped = self.timezone_offset_mins.clamp(-14 * 60, 14 * 60);
        let offset = FixedOffset::east_opt(clamped * 60)
            .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
        let local_in = self.clock_in_utc.with_timezone(&offset);
        let local_end = self.clock_out_utc.unwrap_or(now_utc).with_timezone(&offset);
        local_end.date_naive() > local_in.date_naive()
    }

    pub fn start_break(&mut self, now_utc: DateTime<Utc>, is_paid: bool) -> DomainResult<()> {
        if self.status != ShiftStatus::Active {
            return Err(DomainError::InvalidState(
                "Can only start a break during an active shift".into(),
            ));
        }
        if now_utc < self.clock_in_utc {
            return Err(DomainError::Validation(
                "Break start cannot precede clock-in".into(),
            ));
        }

        self.breaks.push(ShiftBreak {
            id: Uuid::new_v4(),
            shift_id: self.id,
            start_utc: now_utc,
            end_utc: None,
            is_paid,
        });
        self.status = ShiftStatus::OnBreak;
        self.updated_at = now_utc;
        Ok(())
    }

    pub fn end_break(&mut self, now_utc: DateTime<Utc>) -> DomainResult<()> {
        if self.status != ShiftStatus::OnBreak {
            return Err(DomainError::InvalidState(
                "No active break to end".into(),
            ));
        }
        let active_break = self
            .breaks
            .iter_mut()
            .rev()
            .find(|b| b.end_utc.is_none())
            .ok_or_else(|| DomainError::InvalidState("Missing open break record".into()))?;

        if now_utc < active_break.start_utc {
            return Err(DomainError::Validation(
                "Break end cannot precede break start".into(),
            ));
        }

        active_break.end_utc = Some(now_utc);
        self.status = ShiftStatus::Active;
        self.updated_at = now_utc;
        Ok(())
    }

    pub fn clock_out(&mut self, now_utc: DateTime<Utc>, notes: Option<String>) -> DomainResult<()> {
        if self.status == ShiftStatus::Completed {
            return Err(DomainError::InvalidState(
                "Shift is already completed".into(),
            ));
        }
        if now_utc < self.clock_in_utc {
            return Err(DomainError::Validation(
                "Clock-out cannot precede clock-in".into(),
            ));
        }

        // Automatically close any open break at clock-out time.
        if self.status == ShiftStatus::OnBreak {
            self.end_break(now_utc)?;
        }

        self.clock_out_utc = Some(now_utc);
        self.status = ShiftStatus::Completed;
        if let Some(n) = notes {
            let trimmed = n.trim();
            if !trimmed.is_empty() {
                self.notes = trimmed.to_string();
            }
        }
        self.updated_at = now_utc;
        Ok(())
    }

    /// Authoritative duration calculation from persisted UTC timestamps (Rule 7).
    /// Handles overnight shifts across midnight seamlessly.
    pub fn compute_durations(&self, now_utc: DateTime<Utc>) -> DurationSummary {
        let effective_end = self.clock_out_utc.unwrap_or(now_utc);
        let gross_seconds = (effective_end - self.clock_in_utc).num_seconds().max(0);

        let mut unpaid_break_seconds: i64 = 0;
        let mut paid_break_seconds: i64 = 0;
        let mut active_break_seconds: i64 = 0;

        for brk in &self.breaks {
            let brk_end = brk.end_utc.unwrap_or(effective_end);
            let secs = (brk_end - brk.start_utc).num_seconds().max(0);
            if brk.end_utc.is_none() && self.status == ShiftStatus::OnBreak {
                active_break_seconds = secs;
            }
            if brk.is_paid {
                paid_break_seconds += secs;
            } else {
                unpaid_break_seconds += secs;
            }
        }

        let net_worked_seconds = (gross_seconds - unpaid_break_seconds).max(0);

        DurationSummary {
            gross_seconds,
            unpaid_break_seconds,
            paid_break_seconds,
            active_break_seconds,
            net_worked_seconds,
        }
    }
}

fn validate_shift_window(
    clock_in_utc: DateTime<Utc>,
    clock_out_utc: DateTime<Utc>,
    unpaid_break_mins: u32,
    paid_break_mins: u32,
) -> DomainResult<()> {
    if clock_out_utc <= clock_in_utc {
        return Err(DomainError::Validation(
            "Clock-out time must be after clock-in time".into(),
        ));
    }
    let gross_seconds = (clock_out_utc - clock_in_utc).num_seconds();
    if gross_seconds > MAX_SHIFT_SECONDS {
        return Err(DomainError::Validation(
            "A single shift cannot exceed 36 hours".into(),
        ));
    }
    let total_break_secs = (i64::from(unpaid_break_mins) + i64::from(paid_break_mins)) * 60;
    if total_break_secs >= gross_seconds {
        return Err(DomainError::Validation(
            "Break time must be shorter than the shift duration".into(),
        ));
    }
    Ok(())
}

fn synthesize_breaks(
    shift_id: Uuid,
    clock_in_utc: DateTime<Utc>,
    unpaid_break_mins: u32,
    paid_break_mins: u32,
) -> Vec<ShiftBreak> {
    let mut breaks = Vec::new();
    let mut cursor = clock_in_utc;

    if unpaid_break_mins > 0 {
        let end = cursor + Duration::minutes(i64::from(unpaid_break_mins));
        breaks.push(ShiftBreak {
            id: Uuid::new_v4(),
            shift_id,
            start_utc: cursor,
            end_utc: Some(end),
            is_paid: false,
        });
        cursor = end;
    }

    if paid_break_mins > 0 {
        let end = cursor + Duration::minutes(i64::from(paid_break_mins));
        breaks.push(ShiftBreak {
            id: Uuid::new_v4(),
            shift_id,
            start_utc: cursor,
            end_utc: Some(end),
            is_paid: true,
        });
    }

    breaks
}
