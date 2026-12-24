use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeDto {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencyPresetDto {
    pub code: String,
    pub symbol: String,
    pub minor_units: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateProfileInput {
    pub name: String,
    pub role_title: String,
    pub currency_code: String,
    pub currency_symbol: String,
    pub currency_minor_units: u32,
    pub hourly_rate: String,
    pub regular_daily_hours: String,
    pub overtime_multiplier: String,
    pub default_unpaid_break_mins: u32,
    pub accent_tag: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkProfileDto {
    pub id: String,
    pub name: String,
    pub role_title: String,
    pub currency_code: String,
    pub currency_symbol: String,
    pub currency_minor_units: u32,
    pub hourly_rate: String,
    pub formatted_hourly_rate: String,
    pub regular_daily_hours: String,
    pub overtime_multiplier: String,
    pub default_unpaid_break_mins: u32,
    pub accent_tag: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftBreakDto {
    pub id: String,
    pub time_range_label: String,
    pub duration_seconds: i64,
    pub is_paid: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveShiftDto {
    pub id: String,
    pub profile_id: String,
    pub profile_name: String,
    pub clock_in_utc: String,
    pub clock_in_local_display: String,
    pub status: String,
    pub on_break_is_paid: Option<bool>,
    pub gross_seconds: i64,
    pub worked_seconds: i64,
    pub unpaid_break_seconds: i64,
    pub paid_break_seconds: i64,
    pub active_break_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub regular_target_seconds: i64,
    pub is_overnight: bool,
    pub breaks: Vec<ShiftBreakDto>,
    pub formatted_live_pay: String,
    pub formatted_regular_pay: String,
    pub formatted_overtime_pay: String,
    pub formatted_hourly_rate: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletedShiftDto {
    pub id: String,
    pub profile_id: String,
    pub profile_name: String,
    pub clock_in_utc: String,
    pub clock_out_utc: String,
    pub clock_in_local_input: String,
    pub clock_out_local_input: String,
    pub date_label: String,
    pub time_range_label: String,
    pub is_overnight: bool,
    pub entry_source: String,
    pub is_corrected: bool,
    pub last_correction_reason: String,
    pub breaks: Vec<ShiftBreakDto>,
    pub worked_seconds: i64,
    pub unpaid_break_seconds: i64,
    pub paid_break_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub formatted_regular_pay: String,
    pub formatted_overtime_pay: String,
    pub formatted_total_pay: String,
    pub formatted_rate_snapshot: String,
    pub currency_code: String,
    pub notes: String,
    #[serde(default)]
    pub is_paid: bool,
    #[serde(default)]
    pub payout_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardMetricsDto {
    pub formatted_today_pay: String,
    pub formatted_total_pay: String,
    pub total_worked_seconds: i64,
    pub total_overtime_seconds: i64,
    pub completed_shift_count: usize,
    pub audit_log_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayEstimateDto {
    pub worked_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub formatted_regular_pay: String,
    pub formatted_overtime_pay: String,
    pub formatted_total_pay: String,
    pub formatted_hourly_rate: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PaycheckFilterPresetDto {
    #[default]
    AllUnpaid,
    FirstHalf,
    SecondHalf,
    ThisWeek,
    ThisMonth,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PaycheckFilterInput {
    pub preset: PaycheckFilterPresetDto,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaycheckShiftLineDto {
    pub id: String,
    pub date_label: String,
    pub time_range_label: String,
    pub is_overnight: bool,
    pub is_corrected: bool,
    pub worked_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub unpaid_break_seconds: i64,
    #[serde(default)]
    pub paid_break_seconds: i64,
    pub formatted_rate: String,
    pub formatted_pay: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaycheckSummaryDto {
    pub profile_name: String,
    pub period_label: String,
    #[serde(default)]
    pub filter_preset: PaycheckFilterPresetDto,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
    pub shift_count: usize,
    pub worked_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub formatted_regular_pay: String,
    pub formatted_overtime_pay: String,
    pub formatted_total_pay: String,
    #[serde(default)]
    pub shift_ids: Vec<String>,
    pub shifts: Vec<PaycheckShiftLineDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaidPaycheckDto {
    pub id: String,
    pub profile_name: String,
    pub period_label: String,
    pub filter_preset: String,
    pub note: String,
    pub paid_at_label: String,
    pub shift_count: usize,
    pub worked_seconds: i64,
    pub regular_seconds: i64,
    pub overtime_seconds: i64,
    pub formatted_regular_pay: String,
    pub formatted_overtime_pay: String,
    pub formatted_total_pay: String,
    pub shifts: Vec<PaycheckShiftLineDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaycheckExcelDto {
    pub filename: String,
    pub mime_type: String,
    pub base64_content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppBootstrapDto {
    pub theme: ThemeDto,
    pub onboarding_completed: bool,
    pub active_profile_id: Option<String>,
    pub profiles: Vec<WorkProfileDto>,
    pub currency_presets: Vec<CurrencyPresetDto>,
    pub active_shift: Option<ActiveShiftDto>,
    pub recent_shifts: Vec<CompletedShiftDto>,
    pub paycheck: PaycheckSummaryDto,
    #[serde(default)]
    pub paid_paychecks: Vec<PaidPaycheckDto>,
    pub metrics: DashboardMetricsDto,
    pub default_clock_in_local: String,
    pub default_clock_out_local: String,
    pub schema_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualShiftInput {
    pub profile_id: Option<String>,
    pub clock_in_local: String,
    pub clock_out_local: String,
    pub unpaid_break_mins: u32,
    pub paid_break_mins: u32,
    pub notes: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftCorrectionInput {
    pub shift_id: String,
    pub clock_in_local: String,
    pub clock_out_local: String,
    pub unpaid_break_mins: u32,
    pub paid_break_mins: u32,
    pub notes: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum IpcRequest {
    GetBootstrap {
        tz_offset_mins: i32,
    },
    CompleteOnboarding {
        profile: CreateProfileInput,
        theme: ThemeDto,
        tz_offset_mins: i32,
    },
    SetTheme {
        theme: ThemeDto,
        tz_offset_mins: i32,
    },
    CreateWorkProfile {
        profile: CreateProfileInput,
        tz_offset_mins: i32,
    },
    SelectActiveProfile {
        profile_id: String,
        tz_offset_mins: i32,
    },
    ClockIn {
        notes: Option<String>,
        tz_offset_mins: i32,
    },
    StartBreak {
        is_paid: bool,
        tz_offset_mins: i32,
    },
    EndBreak {
        tz_offset_mins: i32,
    },
    ClockOut {
        notes: Option<String>,
        tz_offset_mins: i32,
    },
    CancelActiveShift {
        reason: Option<String>,
        tz_offset_mins: i32,
    },
    CreateManualShift {
        input: ManualShiftInput,
        tz_offset_mins: i32,
    },
    CorrectShift {
        input: ShiftCorrectionInput,
        tz_offset_mins: i32,
    },
    DeleteShift {
        shift_id: String,
        tz_offset_mins: i32,
    },
    EstimateEarnings {
        hours: String,
        unpaid_break_mins: u32,
    },
    ResetOnboardingTour {
        tz_offset_mins: i32,
    },
    QueryPaycheck {
        filter: PaycheckFilterInput,
        tz_offset_mins: i32,
    },
    MarkPaycheckPaid {
        filter: PaycheckFilterInput,
        note: String,
        tz_offset_mins: i32,
    },
    UnmarkPaycheckPaid {
        payout_id: String,
        tz_offset_mins: i32,
    },
    ExportPaycheckXlsx {
        filter: Option<PaycheckFilterInput>,
        payout_id: Option<String>,
        tz_offset_mins: i32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", content = "data")]
#[allow(clippy::large_enum_variant)]
pub enum IpcResponse {
    Bootstrap(AppBootstrapDto),
    Estimate(PayEstimateDto),
    PaycheckView(PaycheckSummaryDto),
    PaycheckExcel(PaycheckExcelDto),
    Error { message: String },
}
