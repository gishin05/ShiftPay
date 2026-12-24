use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::audit::AuditLogEntry;
use crate::error::DomainResult;
use crate::payout::PaycheckPayout;
use crate::profile::WorkProfile;
use crate::settings::AppSettings;
use crate::shift::ShiftRecord;

pub trait SettingsRepository {
    fn get_settings(&self) -> DomainResult<AppSettings>;
    fn save_settings(&self, settings: &AppSettings) -> DomainResult<()>;
}

pub trait WorkProfileRepository {
    fn list_profiles(&self) -> DomainResult<Vec<WorkProfile>>;
    fn get_profile(&self, id: Uuid) -> DomainResult<Option<WorkProfile>>;
    fn save_profile(&self, profile: &WorkProfile) -> DomainResult<()>;
}

pub trait ShiftRepository {
    fn get_active_shift(&self) -> DomainResult<Option<ShiftRecord>>;
    fn get_shift(&self, id: Uuid) -> DomainResult<Option<ShiftRecord>>;
    fn list_completed_shifts(&self, limit: usize) -> DomainResult<Vec<ShiftRecord>>;
    fn save_shift(&self, shift: &ShiftRecord) -> DomainResult<()>;
    fn delete_shift(&self, id: Uuid) -> DomainResult<()>;
    fn has_overlapping_shift(
        &self,
        start_utc: DateTime<Utc>,
        end_utc: DateTime<Utc>,
        exclude_id: Option<Uuid>,
        now_utc: DateTime<Utc>,
    ) -> DomainResult<bool>;
}

pub trait AuditRepository {
    fn append(&self, entry: &AuditLogEntry) -> DomainResult<()>;
    fn count(&self) -> DomainResult<usize>;
}

pub trait PayoutRepository {
    fn save_payout(&self, payout: &PaycheckPayout) -> DomainResult<()>;
    fn get_payout(&self, id: Uuid) -> DomainResult<Option<PaycheckPayout>>;
    fn list_payouts_for_profile(&self, profile_id: Uuid) -> DomainResult<Vec<PaycheckPayout>>;
    fn delete_payout(&self, id: Uuid) -> DomainResult<()>;
}
