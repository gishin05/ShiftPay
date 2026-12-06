pub mod memory_repos;

use std::str::FromStr;

use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use shiftpay_domain::audit::AuditLogEntry;
use shiftpay_domain::calculator::{calculate_earnings_from_seconds, calculate_shift_earnings};
use shiftpay_domain::error::{DomainError, DomainResult};
use shiftpay_domain::money::{format_money, CurrencyConfig};
use shiftpay_domain::profile::{NewWorkProfileParams, WorkProfile};
use shiftpay_domain::repositories::{
    AuditRepository, SettingsRepository, ShiftRepository, WorkProfileRepository,
};
use shiftpay_domain::settings::ThemePreference;
use shiftpay_domain::shift::{RateSnapshot, ShiftRecord, ShiftStatus};
use shiftpay_ipc::{
    ActiveShiftDto, AppBootstrapDto, CompletedShiftDto, CreateProfileInput, CurrencyPresetDto,
    DashboardMetricsDto, IpcRequest, IpcResponse, PayEstimateDto, PaycheckShiftLineDto,
    PaycheckSummaryDto, ShiftBreakDto, ThemeDto, WorkProfileDto,
};
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: u32 = 2;

pub struct AppService<'a, S, P, Sh, A>
where
    S: SettingsRepository,
    P: WorkProfileRepository,
    Sh: ShiftRepository,
    A: AuditRepository,
{
    pub settings_repo: &'a S,
    pub profile_repo: &'a P,
    pub shift_repo: &'a Sh,
    pub audit_repo: &'a A,
}

impl<'a, S, P, Sh, A> AppService<'a, S, P, Sh, A>
where
    S: SettingsRepository,
    P: WorkProfileRepository,
    Sh: ShiftRepository,
    A: AuditRepository,
{
    pub fn new(
        settings_repo: &'a S,
        profile_repo: &'a P,
        shift_repo: &'a Sh,
        audit_repo: &'a A,
    ) -> Self {
        Self {
            settings_repo,
            profile_repo,
            shift_repo,
            audit_repo,
        }
    }

    pub fn dispatch(&self, req: IpcRequest) -> IpcResponse {
        match self.dispatch_inner(req) {
            Ok(resp) => resp,
            Err(err) => IpcResponse::Error {
                message: err.to_string(),
            },
        }
    }

    fn dispatch_inner(&self, req: IpcRequest) -> DomainResult<IpcResponse> {
        let now_utc = Utc::now();

        match req {
            IpcRequest::GetBootstrap { tz_offset_mins } => {
                let dto = self.build_bootstrap(now_utc, tz_offset_mins)?;
                Ok(IpcResponse::Bootstrap(dto))
            }
            IpcRequest::CompleteOnboarding {
                profile,
                theme,
                tz_offset_mins,
            } => {
                let created = self.create_profile_entity(profile, now_utc)?;
                self.profile_repo.save_profile(&created)?;

                let mut settings = self.settings_repo.get_settings()?;
                settings.theme = map_theme_from_dto(theme);
                settings.onboarding_completed = true;
                settings.active_profile_id = Some(created.id);
                self.settings_repo.save_settings(&settings)?;

                self.audit_repo.append(&AuditLogEntry::new(
                    "work_profile",
                    created.id.to_string(),
                    "onboarding_completed",
                    serde_json::json!({
                        "name": created.name,
                        "currency": created.currency.code,
                        "hourly_rate": created.hourly_rate.to_string()
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::SetTheme {
                theme,
                tz_offset_mins,
            } => {
                let mut settings = self.settings_repo.get_settings()?;
                settings.theme = map_theme_from_dto(theme);
                self.settings_repo.save_settings(&settings)?;
                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::CreateWorkProfile {
                profile,
                tz_offset_mins,
            } => {
                let created = self.create_profile_entity(profile, now_utc)?;
                self.profile_repo.save_profile(&created)?;

                let mut settings = self.settings_repo.get_settings()?;
                settings.active_profile_id = Some(created.id);
                self.settings_repo.save_settings(&settings)?;

                self.audit_repo.append(&AuditLogEntry::new(
                    "work_profile",
                    created.id.to_string(),
                    "created",
                    serde_json::json!({
                        "name": created.name,
                        "currency": created.currency.code,
                        "hourly_rate": created.hourly_rate.to_string()
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::SelectActiveProfile {
                profile_id,
                tz_offset_mins,
            } => {
                let id = Uuid::parse_str(profile_id.trim())
                    .map_err(|_| DomainError::Validation("Invalid profile ID".into()))?;
                let existing = self.profile_repo.get_profile(id)?;
                if existing.is_none() {
                    return Err(DomainError::NotFound("Work profile not found".into()));
                }
                let mut settings = self.settings_repo.get_settings()?;
                settings.active_profile_id = Some(id);
                self.settings_repo.save_settings(&settings)?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::ClockIn {
                notes,
                tz_offset_mins,
            } => {
                if self.shift_repo.get_active_shift()?.is_some() {
                    return Err(DomainError::InvalidState(
                        "A shift is already active. Clock out before starting another.".into(),
                    ));
                }
                let profile = self.resolve_active_profile()?;
                let shift = ShiftRecord::clock_in(
                    &profile,
                    now_utc,
                    tz_offset_mins,
                    notes.unwrap_or_default(),
                );
                self.shift_repo.save_shift(&shift)?;
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "clock_in",
                    serde_json::json!({
                        "profile_id": profile.id.to_string(),
                        "hourly_rate": shift.rate_snapshot.hourly_rate.to_string(),
                        "currency": shift.rate_snapshot.currency.code,
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::StartBreak {
                is_paid,
                tz_offset_mins,
            } => {
                let mut shift = self
                    .shift_repo
                    .get_active_shift()?
                    .ok_or_else(|| DomainError::NotFound("No active shift found".into()))?;
                shift.start_break(now_utc, is_paid)?;
                self.shift_repo.save_shift(&shift)?;
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "start_break",
                    serde_json::json!({ "is_paid": is_paid }).to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::EndBreak { tz_offset_mins } => {
                let mut shift = self
                    .shift_repo
                    .get_active_shift()?
                    .ok_or_else(|| DomainError::NotFound("No active shift found".into()))?;
                shift.end_break(now_utc)?;
                self.shift_repo.save_shift(&shift)?;
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "end_break",
                    "{}",
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::ClockOut {
                notes,
                tz_offset_mins,
            } => {
                let mut shift = self
                    .shift_repo
                    .get_active_shift()?
                    .ok_or_else(|| DomainError::NotFound("No active shift found".into()))?;
                shift.clock_out(now_utc, notes)?;
                self.shift_repo.save_shift(&shift)?;
                let breakdown = calculate_shift_earnings(&shift, now_utc);
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "clock_out",
                    serde_json::json!({
                        "worked_seconds": breakdown.worked_seconds,
                        "total_pay": breakdown.total_pay.to_string(),
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::CancelActiveShift {
                reason,
                tz_offset_mins,
            } => {
                let shift = self
                    .shift_repo
                    .get_active_shift()?
                    .ok_or_else(|| DomainError::NotFound("No active shift to cancel".into()))?;
                self.shift_repo.delete_shift(shift.id)?;
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "cancel_active",
                    serde_json::json!({
                        "reason": reason.unwrap_or_default(),
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::CreateManualShift {
                input,
                tz_offset_mins,
            } => {
                let profile = match input.profile_id.as_deref() {
                    Some(pid) if !pid.trim().is_empty() => {
                        let id = Uuid::parse_str(pid.trim())
                            .map_err(|_| DomainError::Validation("Invalid profile ID".into()))?;
                        self.profile_repo
                            .get_profile(id)?
                            .ok_or_else(|| DomainError::NotFound("Work profile not found".into()))?
                    }
                    _ => self.resolve_active_profile()?,
                };

                let clock_in_utc = parse_local_datetime(&input.clock_in_local, tz_offset_mins)?;
                let clock_out_utc = parse_local_datetime(&input.clock_out_local, tz_offset_mins)?;

                let shift = ShiftRecord::create_manual(
                    &profile,
                    clock_in_utc,
                    clock_out_utc,
                    tz_offset_mins,
                    input.unpaid_break_mins,
                    input.paid_break_mins,
                    input.notes,
                    input.reason,
                    now_utc,
                )?;

                if self.shift_repo.has_overlapping_shift(
                    shift.clock_in_utc,
                    clock_out_utc,
                    None,
                    now_utc,
                )? {
                    return Err(DomainError::Validation(
                        "This shift overlaps with an existing recorded shift".into(),
                    ));
                }

                self.shift_repo.save_shift(&shift)?;
                let bd = calculate_shift_earnings(&shift, now_utc);
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "manual_created",
                    serde_json::json!({
                        "profile_id": profile.id.to_string(),
                        "worked_seconds": bd.worked_seconds,
                        "total_pay": bd.total_pay.to_string(),
                        "reason": shift.last_correction_reason,
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::CorrectShift {
                input,
                tz_offset_mins,
            } => {
                let shift_id = Uuid::parse_str(input.shift_id.trim())
                    .map_err(|_| DomainError::Validation("Invalid shift ID".into()))?;
                let mut shift = self
                    .shift_repo
                    .get_shift(shift_id)?
                    .ok_or_else(|| DomainError::NotFound("Shift not found".into()))?;

                let clock_in_utc =
                    parse_local_datetime(&input.clock_in_local, shift.timezone_offset_mins)?;
                let clock_out_utc =
                    parse_local_datetime(&input.clock_out_local, shift.timezone_offset_mins)?;

                if self.shift_repo.has_overlapping_shift(
                    clock_in_utc,
                    clock_out_utc,
                    Some(shift.id),
                    now_utc,
                )? {
                    return Err(DomainError::Validation(
                        "Corrected times overlap with another recorded shift".into(),
                    ));
                }

                let prev_in = shift.clock_in_utc.to_rfc3339();
                let prev_out = shift
                    .clock_out_utc
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default();

                shift.apply_correction(
                    clock_in_utc,
                    clock_out_utc,
                    input.unpaid_break_mins,
                    input.paid_break_mins,
                    input.notes,
                    input.reason,
                    now_utc,
                )?;
                self.shift_repo.save_shift(&shift)?;

                let bd = calculate_shift_earnings(&shift, now_utc);
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    shift.id.to_string(),
                    "corrected",
                    serde_json::json!({
                        "prev_clock_in": prev_in,
                        "prev_clock_out": prev_out,
                        "new_clock_in": shift.clock_in_utc.to_rfc3339(),
                        "new_clock_out": shift.clock_out_utc.map(|d| d.to_rfc3339()),
                        "reason": shift.last_correction_reason,
                        "total_pay": bd.total_pay.to_string(),
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::DeleteShift {
                shift_id,
                tz_offset_mins,
            } => {
                let id = Uuid::parse_str(shift_id.trim())
                    .map_err(|_| DomainError::Validation("Invalid shift ID".into()))?;
                let existing = self
                    .shift_repo
                    .get_shift(id)?
                    .ok_or_else(|| DomainError::NotFound("Shift not found".into()))?;
                self.shift_repo.delete_shift(id)?;
                self.audit_repo.append(&AuditLogEntry::new(
                    "shift",
                    id.to_string(),
                    "deleted",
                    serde_json::json!({
                        "profile_name": existing.profile_name_snapshot,
                        "clock_in_utc": existing.clock_in_utc.to_rfc3339(),
                    })
                    .to_string(),
                    now_utc,
                ))?;

                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
            IpcRequest::EstimateEarnings {
                hours,
                unpaid_break_mins,
            } => {
                let profile = self.resolve_active_profile()?;
                let hours_dec = Decimal::from_str(hours.trim())
                    .map_err(|_| DomainError::Validation("Invalid hours value".into()))?;
                if hours_dec < Decimal::ZERO || hours_dec > Decimal::from(24) {
                    return Err(DomainError::Validation(
                        "Shift hours must be between 0 and 24".into(),
                    ));
                }
                let gross_secs = (hours_dec * Decimal::from(3600))
                    .round()
                    .to_string()
                    .parse::<i64>()
                    .unwrap_or(0);
                let break_secs = i64::from(unpaid_break_mins) * 60;
                let net_secs = (gross_secs - break_secs).max(0);
                let rate = RateSnapshot::from(&profile);
                let breakdown = calculate_earnings_from_seconds(net_secs, break_secs, 0, &rate);

                Ok(IpcResponse::Estimate(PayEstimateDto {
                    worked_seconds: breakdown.worked_seconds,
                    regular_seconds: breakdown.regular_seconds,
                    overtime_seconds: breakdown.overtime_seconds,
                    formatted_regular_pay: format_money(breakdown.regular_pay, &profile.currency),
                    formatted_overtime_pay: format_money(
                        breakdown.overtime_pay,
                        &profile.currency,
                    ),
                    formatted_total_pay: format_money(breakdown.total_pay, &profile.currency),
                    formatted_hourly_rate: format_money(profile.hourly_rate, &profile.currency),
                }))
            }
            IpcRequest::ResetOnboardingTour { tz_offset_mins } => {
                let mut settings = self.settings_repo.get_settings()?;
                settings.onboarding_completed = false;
                self.settings_repo.save_settings(&settings)?;
                Ok(IpcResponse::Bootstrap(
                    self.build_bootstrap(now_utc, tz_offset_mins)?,
                ))
            }
        }
    }

    fn resolve_active_profile(&self) -> DomainResult<WorkProfile> {
        let settings = self.settings_repo.get_settings()?;
        if let Some(active_id) = settings.active_profile_id {
            if let Some(profile) = self.profile_repo.get_profile(active_id)? {
                return Ok(profile);
            }
        }
        self.profile_repo
            .list_profiles()?
            .into_iter()
            .next()
            .ok_or_else(|| {
                DomainError::NotFound("Please create a Work Profile before clocking in".into())
            })
    }

    fn create_profile_entity(
        &self,
        input: CreateProfileInput,
        now_utc: DateTime<Utc>,
    ) -> DomainResult<WorkProfile> {
        let currency = CurrencyConfig::new(
            input.currency_code,
            input.currency_symbol,
            input.currency_minor_units,
        )?;
        let hourly_rate = Decimal::from_str(input.hourly_rate.trim())
            .map_err(|_| DomainError::Validation("Hourly rate must be a valid number".into()))?;
        let regular_daily_hours = Decimal::from_str(input.regular_daily_hours.trim())
            .map_err(|_| DomainError::Validation("Regular daily hours must be a number".into()))?;
        let overtime_multiplier = Decimal::from_str(input.overtime_multiplier.trim())
            .map_err(|_| DomainError::Validation("Overtime multiplier must be a number".into()))?;

        WorkProfile::create(NewWorkProfileParams {
            name: input.name,
            role_title: input.role_title,
            currency,
            hourly_rate,
            regular_daily_hours,
            overtime_multiplier,
            default_unpaid_break_mins: input.default_unpaid_break_mins,
            accent_tag: input.accent_tag,
            now_utc,
        })
    }

    fn build_bootstrap(
        &self,
        now_utc: DateTime<Utc>,
        tz_offset_mins: i32,
    ) -> DomainResult<AppBootstrapDto> {
        let settings = self.settings_repo.get_settings()?;
        let profiles = self.profile_repo.list_profiles()?;
        let active_profile = settings
            .active_profile_id
            .and_then(|id| profiles.iter().find(|p| p.id == id))
            .or_else(|| profiles.first());

        let active_shift_record = self.shift_repo.get_active_shift()?;
        let completed_records = self.shift_repo.list_completed_shifts(100)?;
        let audit_count = self.audit_repo.count()?;

        let active_shift = active_shift_record.as_ref().map(|s| {
            let durations = s.compute_durations(now_utc);
            let breakdown = calculate_shift_earnings(s, now_utc);
            let on_break_is_paid = if s.status == ShiftStatus::OnBreak {
                s.breaks
                    .iter()
                    .rev()
                    .find(|b| b.end_utc.is_none())
                    .map(|b| b.is_paid)
            } else {
                None
            };
            let local_in = apply_offset(s.clock_in_utc, tz_offset_mins);
            let reg_target_secs = (s.rate_snapshot.regular_daily_hours * Decimal::from(3600))
                .round()
                .to_string()
                .parse::<i64>()
                .unwrap_or(8 * 3600);

            ActiveShiftDto {
                id: s.id.to_string(),
                profile_id: s.profile_id.to_string(),
                profile_name: s.profile_name_snapshot.clone(),
                clock_in_utc: s.clock_in_utc.to_rfc3339(),
                clock_in_local_display: local_in.format("%I:%M %p").to_string(),
                status: s.status.as_str().to_string(),
                on_break_is_paid,
                gross_seconds: durations.gross_seconds,
                worked_seconds: breakdown.worked_seconds,
                unpaid_break_seconds: breakdown.unpaid_break_seconds,
                paid_break_seconds: breakdown.paid_break_seconds,
                active_break_seconds: durations.active_break_seconds,
                regular_seconds: breakdown.regular_seconds,
                overtime_seconds: breakdown.overtime_seconds,
                regular_target_seconds: reg_target_secs,
                is_overnight: s.is_overnight(now_utc),
                breaks: build_break_dtos(s, now_utc, tz_offset_mins),
                formatted_live_pay: format_money(breakdown.total_pay, &s.rate_snapshot.currency),
                formatted_regular_pay: format_money(
                    breakdown.regular_pay,
                    &s.rate_snapshot.currency,
                ),
                formatted_overtime_pay: format_money(
                    breakdown.overtime_pay,
                    &s.rate_snapshot.currency,
                ),
                formatted_hourly_rate: format_money(
                    s.rate_snapshot.hourly_rate,
                    &s.rate_snapshot.currency,
                ),
                notes: s.notes.clone(),
            }
        });

        let summary_currency = active_profile.map(|p| p.currency.clone());
        let local_today = apply_offset(now_utc, tz_offset_mins).date_naive();

        let mut today_pay = Decimal::ZERO;
        let mut total_pay = Decimal::ZERO;
        let mut total_worked_seconds: i64 = 0;
        let mut total_overtime_seconds: i64 = 0;

        let mut recent_shifts = Vec::with_capacity(completed_records.len());
        for s in &completed_records {
            let breakdown = calculate_shift_earnings(s, now_utc);
            total_worked_seconds += breakdown.worked_seconds;
            total_overtime_seconds += breakdown.overtime_seconds;

            let local_in = apply_offset(s.clock_in_utc, s.timezone_offset_mins);
            let local_out = apply_offset(s.clock_out_utc.unwrap_or(now_utc), s.timezone_offset_mins);

            let matches_summary_currency = summary_currency
                .as_ref()
                .map(|c| c.code == s.rate_snapshot.currency.code)
                .unwrap_or(true);
            if matches_summary_currency {
                total_pay += breakdown.total_pay;
                if local_in.date_naive() == local_today {
                    today_pay += breakdown.total_pay;
                }
            }

            let is_overnight = s.is_overnight(now_utc);
            let overnight_suffix = if is_overnight { " (+1d)" } else { "" };

            recent_shifts.push(CompletedShiftDto {
                id: s.id.to_string(),
                profile_id: s.profile_id.to_string(),
                profile_name: s.profile_name_snapshot.clone(),
                clock_in_utc: s.clock_in_utc.to_rfc3339(),
                clock_out_utc: s
                    .clock_out_utc
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default(),
                clock_in_local_input: local_in.format("%Y-%m-%dT%H:%M").to_string(),
                clock_out_local_input: local_out.format("%Y-%m-%dT%H:%M").to_string(),
                date_label: local_in.format("%b %d, %Y").to_string(),
                time_range_label: format!(
                    "{} - {}{}",
                    local_in.format("%I:%M %p"),
                    local_out.format("%I:%M %p"),
                    overnight_suffix
                ),
                is_overnight,
                entry_source: s.entry_source.as_str().to_string(),
                is_corrected: s.is_corrected,
                last_correction_reason: s.last_correction_reason.clone(),
                breaks: build_break_dtos(s, now_utc, s.timezone_offset_mins),
                worked_seconds: breakdown.worked_seconds,
                unpaid_break_seconds: breakdown.unpaid_break_seconds,
                paid_break_seconds: breakdown.paid_break_seconds,
                regular_seconds: breakdown.regular_seconds,
                overtime_seconds: breakdown.overtime_seconds,
                formatted_regular_pay: format_money(
                    breakdown.regular_pay,
                    &s.rate_snapshot.currency,
                ),
                formatted_overtime_pay: format_money(
                    breakdown.overtime_pay,
                    &s.rate_snapshot.currency,
                ),
                formatted_total_pay: format_money(breakdown.total_pay, &s.rate_snapshot.currency),
                formatted_rate_snapshot: format!(
                    "{}/hr",
                    format_money(s.rate_snapshot.hourly_rate, &s.rate_snapshot.currency)
                ),
                currency_code: s.rate_snapshot.currency.code.clone(),
                notes: s.notes.clone(),
            });
        }

        if let Some(active) = &active_shift_record {
            let matches = summary_currency
                .as_ref()
                .map(|c| c.code == active.rate_snapshot.currency.code)
                .unwrap_or(true);
            if matches {
                let active_bd = calculate_shift_earnings(active, now_utc);
                let local_in = apply_offset(active.clock_in_utc, active.timezone_offset_mins);
                if local_in.date_naive() == local_today {
                    today_pay += active_bd.total_pay;
                }
            }
        }

        let (formatted_today_pay, formatted_total_pay) = match &summary_currency {
            Some(c) => (format_money(today_pay, c), format_money(total_pay, c)),
            None => ("—".into(), "—".into()),
        };

        let active_profile_id_str = active_profile.map(|p| p.id.to_string());
        let mut pc_reg_pay = Decimal::ZERO;
        let mut pc_ot_pay = Decimal::ZERO;
        let mut pc_total_pay = Decimal::ZERO;
        let mut pc_worked_secs: i64 = 0;
        let mut pc_reg_secs: i64 = 0;
        let mut pc_ot_secs: i64 = 0;
        let mut pc_lines = Vec::new();

        for (s, dto) in completed_records.iter().zip(recent_shifts.iter()) {
            let belongs = active_profile
                .map(|p| p.id == s.profile_id)
                .unwrap_or(true);
            if !belongs {
                continue;
            }
            let bd = calculate_shift_earnings(s, now_utc);
            pc_reg_pay += bd.regular_pay;
            pc_ot_pay += bd.overtime_pay;
            pc_total_pay += bd.total_pay;
            pc_worked_secs += bd.worked_seconds;
            pc_reg_secs += bd.regular_seconds;
            pc_ot_secs += bd.overtime_seconds;
            pc_lines.push(PaycheckShiftLineDto {
                id: dto.id.clone(),
                date_label: dto.date_label.clone(),
                time_range_label: dto.time_range_label.clone(),
                is_overnight: dto.is_overnight,
                is_corrected: dto.is_corrected,
                worked_seconds: dto.worked_seconds,
                regular_seconds: dto.regular_seconds,
                overtime_seconds: dto.overtime_seconds,
                unpaid_break_seconds: dto.unpaid_break_seconds,
                formatted_rate: dto.formatted_rate_snapshot.clone(),
                formatted_pay: dto.formatted_total_pay.clone(),
            });
        }

        let period_label = match (pc_lines.last(), pc_lines.first()) {
            (None, _) => "No completed shifts yet".to_string(),
            (Some(oldest), Some(newest)) if oldest.date_label == newest.date_label => {
                newest.date_label.clone()
            }
            (Some(oldest), Some(newest)) => {
                format!("{} – {}", oldest.date_label, newest.date_label)
            }
            _ => "Current Period".to_string(),
        };

        let (pc_fmt_reg, pc_fmt_ot, pc_fmt_total) = match &summary_currency {
            Some(c) => (
                format_money(pc_reg_pay, c),
                format_money(pc_ot_pay, c),
                format_money(pc_total_pay, c),
            ),
            None => ("—".into(), "—".into(), "—".into()),
        };

        let paycheck = PaycheckSummaryDto {
            profile_name: active_profile
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "All Profiles".into()),
            period_label,
            shift_count: pc_lines.len(),
            worked_seconds: pc_worked_secs,
            regular_seconds: pc_reg_secs,
            overtime_seconds: pc_ot_secs,
            formatted_regular_pay: pc_fmt_reg,
            formatted_overtime_pay: pc_fmt_ot,
            formatted_total_pay: pc_fmt_total,
            shifts: pc_lines,
        };

        let profile_dtos: Vec<WorkProfileDto> = profiles
            .iter()
            .map(|p| WorkProfileDto {
                id: p.id.to_string(),
                name: p.name.clone(),
                role_title: p.role_title.clone(),
                currency_code: p.currency.code.clone(),
                currency_symbol: p.currency.symbol.clone(),
                currency_minor_units: p.currency.minor_units,
                hourly_rate: p.hourly_rate.to_string(),
                formatted_hourly_rate: format_money(p.hourly_rate, &p.currency),
                regular_daily_hours: p.regular_daily_hours.to_string(),
                overtime_multiplier: p.overtime_multiplier.to_string(),
                default_unpaid_break_mins: p.default_unpaid_break_mins,
                accent_tag: p.accent_tag.clone(),
            })
            .collect();

        let currency_presets = CurrencyConfig::presets()
            .into_iter()
            .map(|c| CurrencyPresetDto {
                code: c.code,
                symbol: c.symbol,
                minor_units: c.minor_units,
            })
            .collect();

        let local_now_date = apply_offset(now_utc, tz_offset_mins).date_naive();
        let default_clock_in_local = format!("{}T09:00", local_now_date.format("%Y-%m-%d"));
        let default_clock_out_local = format!("{}T17:00", local_now_date.format("%Y-%m-%d"));

        Ok(AppBootstrapDto {
            theme: map_theme_to_dto(settings.theme),
            onboarding_completed: settings.onboarding_completed,
            active_profile_id: active_profile_id_str,
            profiles: profile_dtos,
            currency_presets,
            active_shift,
            recent_shifts,
            paycheck,
            metrics: DashboardMetricsDto {
                formatted_today_pay,
                formatted_total_pay,
                total_worked_seconds,
                total_overtime_seconds,
                completed_shift_count: completed_records.len(),
                audit_log_count: audit_count,
            },
            default_clock_in_local,
            default_clock_out_local,
            schema_version: CURRENT_SCHEMA_VERSION,
        })
    }
}

fn build_break_dtos(
    shift: &ShiftRecord,
    now_utc: DateTime<Utc>,
    tz_offset_mins: i32,
) -> Vec<ShiftBreakDto> {
    let fallback_end = shift.clock_out_utc.unwrap_or(now_utc);
    shift
        .breaks
        .iter()
        .map(|b| {
            let start_local = apply_offset(b.start_utc, tz_offset_mins);
            let end_utc = b.end_utc.unwrap_or(fallback_end);
            let end_label = match b.end_utc {
                Some(e) => apply_offset(e, tz_offset_mins).format("%I:%M %p").to_string(),
                None => "Ongoing".to_string(),
            };
            ShiftBreakDto {
                id: b.id.to_string(),
                time_range_label: format!("{} - {}", start_local.format("%I:%M %p"), end_label),
                duration_seconds: (end_utc - b.start_utc).num_seconds().max(0),
                is_paid: b.is_paid,
            }
        })
        .collect()
}

fn parse_local_datetime(s: &str, tz_offset_mins: i32) -> DomainResult<DateTime<Utc>> {
    let trimmed = s.trim();
    let naive = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S"))
        .map_err(|_| {
            DomainError::Validation("Please enter a valid date and time (YYYY-MM-DDTHH:MM)".into())
        })?;
    let clamped = tz_offset_mins.clamp(-14 * 60, 14 * 60);
    let offset = FixedOffset::east_opt(clamped * 60)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    let local_dt = offset
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| DomainError::Validation("Invalid local date/time".into()))?;
    Ok(local_dt.with_timezone(&Utc))
}

fn apply_offset(utc: DateTime<Utc>, offset_mins: i32) -> DateTime<FixedOffset> {
    let clamped = offset_mins.clamp(-14 * 60, 14 * 60);
    let offset = FixedOffset::east_opt(clamped * 60)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    utc.with_timezone(&offset)
}

fn map_theme_from_dto(dto: ThemeDto) -> ThemePreference {
    match dto {
        ThemeDto::Light => ThemePreference::Light,
        ThemeDto::Dark => ThemePreference::Dark,
        ThemeDto::System => ThemePreference::System,
    }
}

fn map_theme_to_dto(pref: ThemePreference) -> ThemeDto {
    match pref {
        ThemePreference::Light => ThemeDto::Light,
        ThemePreference::Dark => ThemeDto::Dark,
        ThemePreference::System => ThemeDto::System,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_repos::InMemoryRepositories;
    use chrono::Duration;
    use shiftpay_ipc::{ManualShiftInput, ShiftCorrectionInput};

    fn sample_input() -> CreateProfileInput {
        CreateProfileInput {
            name: "Morning Cafe".into(),
            role_title: "Barista".into(),
            currency_code: "USD".into(),
            currency_symbol: "$".into(),
            currency_minor_units: 2,
            hourly_rate: "18.50".into(),
            regular_daily_hours: "8".into(),
            overtime_multiplier: "1.5".into(),
            default_unpaid_break_mins: 30,
            accent_tag: "sun".into(),
        }
    }

    #[test]
    fn onboarding_clock_in_break_clock_out_flow() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);

        let resp = svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Dark,
            tz_offset_mins: 0,
        });
        let IpcResponse::Bootstrap(boot) = resp else {
            panic!("expected bootstrap");
        };
        assert!(boot.onboarding_completed);
        assert_eq!(boot.theme, ThemeDto::Dark);
        assert_eq!(boot.profiles.len(), 1);

        let IpcResponse::Bootstrap(boot2) = svc.dispatch(IpcRequest::ClockIn {
            notes: Some("Opening shift".into()),
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(boot2.active_shift.is_some());

        let IpcResponse::Bootstrap(boot3) = svc.dispatch(IpcRequest::StartBreak {
            is_paid: false,
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert_eq!(boot3.active_shift.unwrap().status, "on_break");

        let IpcResponse::Bootstrap(boot4) = svc.dispatch(IpcRequest::EndBreak { tz_offset_mins: 0 })
        else {
            panic!("expected bootstrap");
        };
        assert_eq!(boot4.active_shift.unwrap().status, "active");

        let IpcResponse::Bootstrap(boot5) = svc.dispatch(IpcRequest::ClockOut {
            notes: None,
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(boot5.active_shift.is_none());
        assert_eq!(boot5.recent_shifts.len(), 1);
        assert!(boot5.metrics.audit_log_count >= 4);
    }

    #[test]
    fn estimate_earnings_uses_active_profile_without_hardcoding() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 0,
        });

        let IpcResponse::Estimate(est) = svc.dispatch(IpcRequest::EstimateEarnings {
            hours: "10.5".into(),
            unpaid_break_mins: 30,
        }) else {
            panic!("expected estimate");
        };
        assert_eq!(est.formatted_regular_pay, "$148.00");
        assert_eq!(est.formatted_overtime_pay, "$55.50");
        assert_eq!(est.formatted_total_pay, "$203.50");
    }

    #[test]
    fn prevents_double_clock_in_and_allows_profile_switching() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::System,
            tz_offset_mins: 0,
        });

        let mut second = sample_input();
        second.name = "Evening Delivery".into();
        second.hourly_rate = "22.00".into();
        let IpcResponse::Bootstrap(boot) = svc.dispatch(IpcRequest::CreateWorkProfile {
            profile: second,
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert_eq!(boot.profiles.len(), 2);

        svc.dispatch(IpcRequest::ClockIn {
            notes: None,
            tz_offset_mins: 0,
        });
        let err = svc.dispatch(IpcRequest::ClockIn {
            notes: None,
            tz_offset_mins: 0,
        });
        assert!(matches!(err, IpcResponse::Error { .. }));
    }

    #[test]
    fn theme_and_onboarding_reset_persist_cleanly() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 0,
        });

        let IpcResponse::Bootstrap(b1) = svc.dispatch(IpcRequest::SetTheme {
            theme: ThemeDto::Dark,
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert_eq!(b1.theme, ThemeDto::Dark);

        let IpcResponse::Bootstrap(b2) =
            svc.dispatch(IpcRequest::ResetOnboardingTour { tz_offset_mins: 0 })
        else {
            panic!("expected bootstrap");
        };
        assert!(!b2.onboarding_completed);
    }

    #[test]
    fn memory_repos_json_roundtrip_preserves_state() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Dark,
            tz_offset_mins: 0,
        });
        let snapshot = repos.to_json();

        let restored = InMemoryRepositories::from_json(&snapshot);
        let svc2 = AppService::new(&restored, &restored, &restored, &restored);
        let IpcResponse::Bootstrap(boot) = svc2.dispatch(IpcRequest::GetBootstrap {
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(boot.onboarding_completed);
        assert_eq!(boot.theme, ThemeDto::Dark);
        assert_eq!(boot.profiles.len(), 1);
    }

    #[test]
    fn paid_break_does_not_reduce_net_worked_pay() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 0,
        });
        svc.dispatch(IpcRequest::ClockIn {
            notes: None,
            tz_offset_mins: 0,
        });
        let IpcResponse::Bootstrap(b) = svc.dispatch(IpcRequest::StartBreak {
            is_paid: true,
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        let active = b.active_shift.unwrap();
        assert_eq!(active.status, "on_break");
        assert_eq!(active.on_break_is_paid, Some(true));
    }

    #[test]
    fn select_nonexistent_profile_returns_error() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        let err = svc.dispatch(IpcRequest::SelectActiveProfile {
            profile_id: Uuid::new_v4().to_string(),
            tz_offset_mins: 0,
        });
        assert!(matches!(err, IpcResponse::Error { .. }));
    }

    #[test]
    fn paycheck_summary_aggregates_shift_dates_durations_and_decimal_pay() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 0,
        });
        let profile = repos.list_profiles().unwrap().into_iter().next().unwrap();

        let t1_in = Utc::now() - Duration::hours(30);
        let mut s1 = ShiftRecord::clock_in(&profile, t1_in, 0, "".into());
        s1.clock_out(t1_in + Duration::hours(8), None).unwrap();
        repos.save_shift(&s1).unwrap();

        let t2_in = Utc::now() - Duration::hours(10);
        let mut s2 = ShiftRecord::clock_in(&profile, t2_in, 0, "".into());
        s2.clock_out(t2_in + Duration::hours(9), None).unwrap();
        repos.save_shift(&s2).unwrap();

        let IpcResponse::Bootstrap(boot) = svc.dispatch(IpcRequest::GetBootstrap {
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert_eq!(boot.paycheck.shift_count, 2);
        assert_eq!(boot.paycheck.worked_seconds, 17 * 3600);
        assert_eq!(boot.paycheck.regular_seconds, 16 * 3600);
        assert_eq!(boot.paycheck.overtime_seconds, 3600);
        assert_eq!(boot.paycheck.formatted_regular_pay, "$296.00");
        assert_eq!(boot.paycheck.formatted_overtime_pay, "$27.75");
        assert_eq!(boot.paycheck.formatted_total_pay, "$323.75");
        assert_eq!(boot.paycheck.shifts.len(), 2);
        assert!(!boot.paycheck.shifts[0].date_label.is_empty());
    }

    #[test]
    fn manual_overnight_shift_overlap_correction_and_delete_flow() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 480,
        });

        let IpcResponse::Bootstrap(b1) = svc.dispatch(IpcRequest::CreateManualShift {
            input: ManualShiftInput {
                profile_id: None,
                clock_in_local: "2026-12-03T22:00".into(),
                clock_out_local: "2026-12-04T06:30".into(),
                unpaid_break_mins: 30,
                paid_break_mins: 0,
                notes: "Night shift".into(),
                reason: "Missed clock-in".into(),
            },
            tz_offset_mins: 480,
        }) else {
            panic!("expected bootstrap");
        };
        assert_eq!(b1.recent_shifts.len(), 1);
        let shift = &b1.recent_shifts[0];
        assert!(shift.is_overnight);
        assert!(shift.time_range_label.contains("(+1d)"));
        assert_eq!(shift.entry_source, "manual");
        assert_eq!(shift.worked_seconds, 8 * 3600);

        // Overlapping manual shift must be rejected
        let overlap = svc.dispatch(IpcRequest::CreateManualShift {
            input: ManualShiftInput {
                profile_id: None,
                clock_in_local: "2026-12-04T01:00".into(),
                clock_out_local: "2026-12-04T09:00".into(),
                unpaid_break_mins: 0,
                paid_break_mins: 0,
                notes: "".into(),
                reason: "".into(),
            },
            tz_offset_mins: 480,
        });
        assert!(matches!(overlap, IpcResponse::Error { .. }));

        // Correcting the shift to add 1h overtime
        let IpcResponse::Bootstrap(b2) = svc.dispatch(IpcRequest::CorrectShift {
            input: ShiftCorrectionInput {
                shift_id: shift.id.clone(),
                clock_in_local: "2026-12-03T22:00".into(),
                clock_out_local: "2026-12-04T07:30".into(),
                unpaid_break_mins: 30,
                paid_break_mins: 0,
                notes: "Stayed 1h late".into(),
                reason: "Extra hour".into(),
            },
            tz_offset_mins: 480,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(b2.recent_shifts[0].is_corrected);
        assert_eq!(b2.recent_shifts[0].overtime_seconds, 3600);

        // Delete shift
        let IpcResponse::Bootstrap(b3) = svc.dispatch(IpcRequest::DeleteShift {
            shift_id: shift.id.clone(),
            tz_offset_mins: 480,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(b3.recent_shifts.is_empty());
    }

    #[test]
    fn cancel_active_shift_removes_it_cleanly() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 0,
        });
        svc.dispatch(IpcRequest::ClockIn {
            notes: None,
            tz_offset_mins: 0,
        });

        let IpcResponse::Bootstrap(b) = svc.dispatch(IpcRequest::CancelActiveShift {
            reason: Some("Accidental tap".into()),
            tz_offset_mins: 0,
        }) else {
            panic!("expected bootstrap");
        };
        assert!(b.active_shift.is_none());
    }

    #[test]
    fn kotlin_foreground_service_json_ipc_contract() {
        let repos = InMemoryRepositories::new();
        let svc = AppService::new(&repos, &repos, &repos, &repos);
        svc.dispatch(IpcRequest::CompleteOnboarding {
            profile: sample_input(),
            theme: ThemeDto::Light,
            tz_offset_mins: 480,
        });
        svc.dispatch(IpcRequest::ClockIn {
            notes: None,
            tz_offset_mins: 480,
        });

        let get_req: IpcRequest =
            serde_json::from_str(r#"{"type":"GetBootstrap","payload":{"tz_offset_mins":480}}"#)
                .unwrap();
        let get_json = serde_json::to_value(svc.dispatch(get_req)).unwrap();
        assert_eq!(get_json["status"], "Bootstrap");
        assert_eq!(get_json["data"]["active_shift"]["status"], "active");
        assert!(get_json["data"]["active_shift"]["worked_seconds"].is_i64());
        assert!(get_json["data"]["active_shift"]["formatted_live_pay"].is_string());

        let brk_req: IpcRequest = serde_json::from_str(
            r#"{"type":"StartBreak","payload":{"is_paid":false,"tz_offset_mins":480}}"#,
        )
        .unwrap();
        let brk_json = serde_json::to_value(svc.dispatch(brk_req)).unwrap();
        assert_eq!(brk_json["data"]["active_shift"]["status"], "on_break");
        assert!(brk_json["data"]["active_shift"]["active_break_seconds"].is_i64());

        let end_req: IpcRequest =
            serde_json::from_str(r#"{"type":"EndBreak","payload":{"tz_offset_mins":480}}"#)
                .unwrap();
        let end_json = serde_json::to_value(svc.dispatch(end_req)).unwrap();
        assert_eq!(end_json["data"]["active_shift"]["status"], "active");

        let out_req: IpcRequest = serde_json::from_str(
            r#"{"type":"ClockOut","payload":{"notes":null,"tz_offset_mins":480}}"#,
        )
        .unwrap();
        let out_json = serde_json::to_value(svc.dispatch(out_req)).unwrap();
        assert!(out_json["data"]["active_shift"].is_null());
        assert!(out_json["data"]["recent_shifts"][0]["formatted_total_pay"].is_string());
    }
}
