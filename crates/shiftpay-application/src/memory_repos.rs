use std::cell::RefCell;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use shiftpay_domain::audit::AuditLogEntry;
use shiftpay_domain::error::DomainResult;
use shiftpay_domain::payout::PaycheckPayout;
use shiftpay_domain::profile::WorkProfile;
use shiftpay_domain::repositories::{
    AuditRepository, PayoutRepository, SettingsRepository, ShiftRepository, WorkProfileRepository,
};
use shiftpay_domain::settings::AppSettings;
use shiftpay_domain::shift::{ShiftRecord, ShiftStatus};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub settings: AppSettings,
    pub profiles: Vec<WorkProfile>,
    pub shifts: Vec<ShiftRecord>,
    #[serde(default)]
    pub payouts: Vec<PaycheckPayout>,
    pub audit_logs: Vec<AuditLogEntry>,
}

/// Thread-local / single-threaded in-memory repository suite used in unit tests
/// and browser WASM preview mode (backed by localStorage snapshots).
#[derive(Debug, Default)]
pub struct InMemoryRepositories {
    state: RefCell<MemorySnapshot>,
}

impl InMemoryRepositories {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_json(json: &str) -> Self {
        let parsed = serde_json::from_str::<MemorySnapshot>(json).unwrap_or_default();
        Self {
            state: RefCell::new(parsed),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&*self.state.borrow()).unwrap_or_else(|_| "{}".into())
    }
}

impl SettingsRepository for InMemoryRepositories {
    fn get_settings(&self) -> DomainResult<AppSettings> {
        Ok(self.state.borrow().settings.clone())
    }

    fn save_settings(&self, settings: &AppSettings) -> DomainResult<()> {
        self.state.borrow_mut().settings = settings.clone();
        Ok(())
    }
}

impl WorkProfileRepository for InMemoryRepositories {
    fn list_profiles(&self) -> DomainResult<Vec<WorkProfile>> {
        let mut list: Vec<WorkProfile> = self
            .state
            .borrow()
            .profiles
            .iter()
            .filter(|p| !p.is_archived)
            .cloned()
            .collect();
        list.sort_by_key(|a| a.created_at);
        Ok(list)
    }

    fn get_profile(&self, id: Uuid) -> DomainResult<Option<WorkProfile>> {
        Ok(self
            .state
            .borrow()
            .profiles
            .iter()
            .find(|p| p.id == id && !p.is_archived)
            .cloned())
    }

    fn save_profile(&self, profile: &WorkProfile) -> DomainResult<()> {
        let mut state = self.state.borrow_mut();
        if let Some(existing) = state.profiles.iter_mut().find(|p| p.id == profile.id) {
            *existing = profile.clone();
        } else {
            state.profiles.push(profile.clone());
        }
        Ok(())
    }
}

impl ShiftRepository for InMemoryRepositories {
    fn get_active_shift(&self) -> DomainResult<Option<ShiftRecord>> {
        Ok(self
            .state
            .borrow()
            .shifts
            .iter()
            .find(|s| s.status != ShiftStatus::Completed)
            .cloned())
    }

    fn get_shift(&self, id: Uuid) -> DomainResult<Option<ShiftRecord>> {
        Ok(self
            .state
            .borrow()
            .shifts
            .iter()
            .find(|s| s.id == id)
            .cloned())
    }

    fn list_completed_shifts(&self, limit: usize) -> DomainResult<Vec<ShiftRecord>> {
        let mut map: HashMap<Uuid, ShiftRecord> = HashMap::new();
        for s in &self.state.borrow().shifts {
            if s.status == ShiftStatus::Completed {
                map.insert(s.id, s.clone());
            }
        }
        let mut list: Vec<ShiftRecord> = map.into_values().collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.clock_in_utc));
        list.truncate(limit);
        Ok(list)
    }

    fn save_shift(&self, shift: &ShiftRecord) -> DomainResult<()> {
        let mut state = self.state.borrow_mut();
        if let Some(existing) = state.shifts.iter_mut().find(|s| s.id == shift.id) {
            *existing = shift.clone();
        } else {
            state.shifts.push(shift.clone());
        }
        Ok(())
    }

    fn delete_shift(&self, id: Uuid) -> DomainResult<()> {
        self.state.borrow_mut().shifts.retain(|s| s.id != id);
        Ok(())
    }

    fn has_overlapping_shift(
        &self,
        start_utc: chrono::DateTime<chrono::Utc>,
        end_utc: chrono::DateTime<chrono::Utc>,
        exclude_id: Option<Uuid>,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) -> DomainResult<bool> {
        let state = self.state.borrow();
        Ok(state.shifts.iter().any(|s| {
            if exclude_id == Some(s.id) {
                return false;
            }
            let s_end = s.clock_out_utc.unwrap_or(now_utc);
            start_utc < s_end && end_utc > s.clock_in_utc
        }))
    }
}

impl AuditRepository for InMemoryRepositories {
    fn append(&self, entry: &AuditLogEntry) -> DomainResult<()> {
        self.state.borrow_mut().audit_logs.push(entry.clone());
        Ok(())
    }

    fn count(&self) -> DomainResult<usize> {
        Ok(self.state.borrow().audit_logs.len())
    }
}

impl PayoutRepository for InMemoryRepositories {
    fn save_payout(&self, payout: &PaycheckPayout) -> DomainResult<()> {
        let mut state = self.state.borrow_mut();
        if let Some(existing) = state.payouts.iter_mut().find(|p| p.id == payout.id) {
            *existing = payout.clone();
        } else {
            state.payouts.push(payout.clone());
        }
        Ok(())
    }

    fn get_payout(&self, id: Uuid) -> DomainResult<Option<PaycheckPayout>> {
        Ok(self
            .state
            .borrow()
            .payouts
            .iter()
            .find(|p| p.id == id)
            .cloned())
    }

    fn list_payouts_for_profile(&self, profile_id: Uuid) -> DomainResult<Vec<PaycheckPayout>> {
        let mut list: Vec<PaycheckPayout> = self
            .state
            .borrow()
            .payouts
            .iter()
            .filter(|p| p.profile_id == profile_id)
            .cloned()
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.paid_at_utc));
        Ok(list)
    }

    fn delete_payout(&self, id: Uuid) -> DomainResult<()> {
        self.state.borrow_mut().payouts.retain(|p| p.id != id);
        Ok(())
    }
}
