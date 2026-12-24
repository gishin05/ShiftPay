use std::str::FromStr;

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension};
use rust_decimal::Decimal;
use shiftpay_domain::audit::AuditLogEntry;
use shiftpay_domain::error::{DomainError, DomainResult};
use shiftpay_domain::money::CurrencyConfig;
use shiftpay_domain::payout::PaycheckPayout;
use shiftpay_domain::profile::WorkProfile;
use shiftpay_domain::repositories::{
    AuditRepository, PayoutRepository, SettingsRepository, ShiftRepository, WorkProfileRepository,
};
use shiftpay_domain::settings::{AppSettings, ThemePreference};
use shiftpay_domain::shift::{EntrySource, RateSnapshot, ShiftBreak, ShiftRecord, ShiftStatus};
use uuid::Uuid;

use crate::database::SqliteDatabase;

fn map_sql_err(e: rusqlite::Error) -> DomainError {
    DomainError::Storage(e.to_string())
}

fn parse_uuid(s: &str) -> DomainResult<Uuid> {
    Uuid::parse_str(s).map_err(|e| DomainError::Storage(format!("Invalid UUID '{s}': {e}")))
}

fn parse_dt(s: &str) -> DomainResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| DomainError::Storage(format!("Invalid timestamp '{s}': {e}")))
}

fn parse_dec(s: &str) -> DomainResult<Decimal> {
    Decimal::from_str(s).map_err(|e| DomainError::Storage(format!("Invalid decimal '{s}': {e}")))
}

#[derive(Clone)]
pub struct SqliteRepositorySuite {
    db: SqliteDatabase,
}

impl SqliteRepositorySuite {
    pub fn new(db: SqliteDatabase) -> Self {
        Self { db }
    }

    fn load_breaks_for_shift(
        conn: &rusqlite::Connection,
        shift_id: &str,
    ) -> DomainResult<Vec<ShiftBreak>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, shift_id, start_utc, end_utc, is_paid
                 FROM shift_breaks
                 WHERE shift_id = ?1
                 ORDER BY start_utc ASC",
            )
            .map_err(map_sql_err)?;

        let rows = stmt
            .query_map([shift_id], |row| {
                let id_s: String = row.get(0)?;
                let shift_id_s: String = row.get(1)?;
                let start_s: String = row.get(2)?;
                let end_s: Option<String> = row.get(3)?;
                let is_paid: i64 = row.get(4)?;
                Ok((id_s, shift_id_s, start_s, end_s, is_paid != 0))
            })
            .map_err(map_sql_err)?;

        let mut breaks = Vec::new();
        for row in rows {
            let (id_s, shift_id_s, start_s, end_s, is_paid) = row.map_err(map_sql_err)?;
            breaks.push(ShiftBreak {
                id: parse_uuid(&id_s)?,
                shift_id: parse_uuid(&shift_id_s)?,
                start_utc: parse_dt(&start_s)?,
                end_utc: end_s.as_deref().map(parse_dt).transpose()?,
                is_paid,
            });
        }
        Ok(breaks)
    }

    fn row_to_shift(
        conn: &rusqlite::Connection,
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<Result<ShiftRecord, DomainError>> {
        let id_s: String = row.get(0)?;
        let profile_id_s: String = row.get(1)?;
        let profile_name: String = row.get(2)?;
        let clock_in_s: String = row.get(3)?;
        let clock_out_s: Option<String> = row.get(4)?;
        let tz_offset: i32 = row.get(5)?;
        let status_s: String = row.get(6)?;
        let rate_s: String = row.get(7)?;
        let cur_code: String = row.get(8)?;
        let cur_sym: String = row.get(9)?;
        let cur_minor: u32 = row.get(10)?;
        let reg_hours_s: String = row.get(11)?;
        let ot_mult_s: String = row.get(12)?;
        let notes: String = row.get(13)?;
        let entry_source_s: String = row.get(14)?;
        let is_corrected: i64 = row.get(15)?;
        let last_reason: String = row.get(16)?;
        let corrected_at_s: Option<String> = row.get(17)?;
        let created_s: String = row.get(18)?;
        let updated_s: String = row.get(19)?;
        let payout_id_s: Option<String> = row.get(20)?;
        let paid_at_s: Option<String> = row.get(21)?;

        Ok((|| {
            let breaks = Self::load_breaks_for_shift(conn, &id_s)?;
            Ok(ShiftRecord {
                id: parse_uuid(&id_s)?,
                profile_id: parse_uuid(&profile_id_s)?,
                profile_name_snapshot: profile_name,
                clock_in_utc: parse_dt(&clock_in_s)?,
                clock_out_utc: clock_out_s.as_deref().map(parse_dt).transpose()?,
                timezone_offset_mins: tz_offset,
                status: ShiftStatus::parse(&status_s)?,
                rate_snapshot: RateSnapshot {
                    hourly_rate: parse_dec(&rate_s)?,
                    currency: CurrencyConfig::new(cur_code, cur_sym, cur_minor)?,
                    regular_daily_hours: parse_dec(&reg_hours_s)?,
                    overtime_multiplier: parse_dec(&ot_mult_s)?,
                },
                breaks,
                notes,
                entry_source: EntrySource::parse(&entry_source_s),
                is_corrected: is_corrected != 0,
                last_correction_reason: last_reason,
                corrected_at_utc: corrected_at_s.as_deref().map(parse_dt).transpose()?,
                payout_id: payout_id_s.as_deref().map(parse_uuid).transpose()?,
                paid_at_utc: paid_at_s.as_deref().map(parse_dt).transpose()?,
                created_at: parse_dt(&created_s)?,
                updated_at: parse_dt(&updated_s)?,
            })
        })())
    }
}

impl SettingsRepository for SqliteRepositorySuite {
    fn get_settings(&self) -> DomainResult<AppSettings> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let row = conn
            .query_row(
                "SELECT theme, onboarding_completed, active_profile_id FROM app_settings WHERE id = 1",
                [],
                |row| {
                    let theme_s: String = row.get(0)?;
                    let onboarding: i64 = row.get(1)?;
                    let active_id_s: Option<String> = row.get(2)?;
                    Ok((theme_s, onboarding != 0, active_id_s))
                },
            )
            .optional()
            .map_err(map_sql_err)?;

        match row {
            Some((theme_s, onboarding_completed, active_id_s)) => Ok(AppSettings {
                theme: ThemePreference::parse(&theme_s),
                onboarding_completed,
                active_profile_id: active_id_s.as_deref().map(parse_uuid).transpose()?,
            }),
            None => Ok(AppSettings::default()),
        }
    }

    fn save_settings(&self, settings: &AppSettings) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO app_settings (id, theme, onboarding_completed, active_profile_id)
             VALUES (1, ?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                theme = excluded.theme,
                onboarding_completed = excluded.onboarding_completed,
                active_profile_id = excluded.active_profile_id",
            params![
                settings.theme.as_str(),
                if settings.onboarding_completed { 1 } else { 0 },
                settings.active_profile_id.map(|id| id.to_string()),
            ],
        )
        .map_err(map_sql_err)?;
        Ok(())
    }
}

impl WorkProfileRepository for SqliteRepositorySuite {
    fn list_profiles(&self) -> DomainResult<Vec<WorkProfile>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, role_title, currency_code, currency_symbol, currency_minor_units,
                        hourly_rate, regular_daily_hours, overtime_multiplier,
                        default_unpaid_break_mins, accent_tag, is_archived, created_at, updated_at
                 FROM work_profiles
                 WHERE is_archived = 0
                 ORDER BY created_at ASC",
            )
            .map_err(map_sql_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, u32>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, i64>(11)? != 0,
                    row.get::<_, String>(12)?,
                    row.get::<_, String>(13)?,
                ))
            })
            .map_err(map_sql_err)?;

        let mut list = Vec::new();
        for row in rows {
            let (
                id_s,
                name,
                role_title,
                c_code,
                c_sym,
                c_minor,
                rate_s,
                reg_s,
                ot_s,
                brk_mins,
                accent,
                archived,
                created_s,
                updated_s,
            ) = row.map_err(map_sql_err)?;
            list.push(WorkProfile {
                id: parse_uuid(&id_s)?,
                name,
                role_title,
                currency: CurrencyConfig::new(c_code, c_sym, c_minor)?,
                hourly_rate: parse_dec(&rate_s)?,
                regular_daily_hours: parse_dec(&reg_s)?,
                overtime_multiplier: parse_dec(&ot_s)?,
                default_unpaid_break_mins: brk_mins,
                accent_tag: accent,
                is_archived: archived,
                created_at: parse_dt(&created_s)?,
                updated_at: parse_dt(&updated_s)?,
            });
        }
        Ok(list)
    }

    fn get_profile(&self, id: Uuid) -> DomainResult<Option<WorkProfile>> {
        Ok(self.list_profiles()?.into_iter().find(|p| p.id == id))
    }

    fn save_profile(&self, profile: &WorkProfile) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO work_profiles (
                id, name, role_title, currency_code, currency_symbol, currency_minor_units,
                hourly_rate, regular_daily_hours, overtime_multiplier,
                default_unpaid_break_mins, accent_tag, is_archived, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                role_title = excluded.role_title,
                currency_code = excluded.currency_code,
                currency_symbol = excluded.currency_symbol,
                currency_minor_units = excluded.currency_minor_units,
                hourly_rate = excluded.hourly_rate,
                regular_daily_hours = excluded.regular_daily_hours,
                overtime_multiplier = excluded.overtime_multiplier,
                default_unpaid_break_mins = excluded.default_unpaid_break_mins,
                accent_tag = excluded.accent_tag,
                is_archived = excluded.is_archived,
                updated_at = excluded.updated_at",
            params![
                profile.id.to_string(),
                profile.name,
                profile.role_title,
                profile.currency.code,
                profile.currency.symbol,
                profile.currency.minor_units,
                profile.hourly_rate.to_string(),
                profile.regular_daily_hours.to_string(),
                profile.overtime_multiplier.to_string(),
                profile.default_unpaid_break_mins,
                profile.accent_tag,
                if profile.is_archived { 1 } else { 0 },
                profile.created_at.to_rfc3339(),
                profile.updated_at.to_rfc3339(),
            ],
        )
        .map_err(map_sql_err)?;
        Ok(())
    }
}

impl ShiftRepository for SqliteRepositorySuite {
    fn get_active_shift(&self) -> DomainResult<Option<ShiftRecord>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let res = conn
            .query_row(
                "SELECT id, profile_id, profile_name_snapshot, clock_in_utc, clock_out_utc,
                        timezone_offset_mins, status, hourly_rate_snapshot,
                        currency_code_snapshot, currency_symbol_snapshot, currency_minor_units_snapshot,
                        regular_daily_hours_snapshot, overtime_multiplier_snapshot,
                        notes, entry_source, is_corrected, last_correction_reason, corrected_at_utc,
                        created_at, updated_at, payout_id, paid_at_utc
                 FROM shifts
                 WHERE status != 'completed'
                 ORDER BY clock_in_utc DESC
                 LIMIT 1",
                [],
                |row| Self::row_to_shift(&conn, row),
            )
            .optional()
            .map_err(map_sql_err)?;

        match res {
            Some(inner) => Ok(Some(inner?)),
            None => Ok(None),
        }
    }

    fn get_shift(&self, id: Uuid) -> DomainResult<Option<ShiftRecord>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let res = conn
            .query_row(
                "SELECT id, profile_id, profile_name_snapshot, clock_in_utc, clock_out_utc,
                        timezone_offset_mins, status, hourly_rate_snapshot,
                        currency_code_snapshot, currency_symbol_snapshot, currency_minor_units_snapshot,
                        regular_daily_hours_snapshot, overtime_multiplier_snapshot,
                        notes, entry_source, is_corrected, last_correction_reason, corrected_at_utc,
                        created_at, updated_at, payout_id, paid_at_utc
                 FROM shifts
                 WHERE id = ?1",
                [id.to_string()],
                |row| Self::row_to_shift(&conn, row),
            )
            .optional()
            .map_err(map_sql_err)?;

        match res {
            Some(inner) => Ok(Some(inner?)),
            None => Ok(None),
        }
    }

    fn list_completed_shifts(&self, limit: usize) -> DomainResult<Vec<ShiftRecord>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, profile_id, profile_name_snapshot, clock_in_utc, clock_out_utc,
                        timezone_offset_mins, status, hourly_rate_snapshot,
                        currency_code_snapshot, currency_symbol_snapshot, currency_minor_units_snapshot,
                        regular_daily_hours_snapshot, overtime_multiplier_snapshot,
                        notes, entry_source, is_corrected, last_correction_reason, corrected_at_utc,
                        created_at, updated_at, payout_id, paid_at_utc
                 FROM shifts
                 WHERE status = 'completed'
                 ORDER BY clock_in_utc DESC
                 LIMIT ?1",
            )
            .map_err(map_sql_err)?;

        let rows = stmt
            .query_map([limit as i64], |row| Self::row_to_shift(&conn, row))
            .map_err(map_sql_err)?;

        let mut list = Vec::new();
        for row in rows {
            list.push(row.map_err(map_sql_err)??);
        }
        Ok(list)
    }

    fn save_shift(&self, shift: &ShiftRecord) -> DomainResult<()> {
        let mut conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let tx = conn.transaction().map_err(map_sql_err)?;

        tx.execute(
            "INSERT INTO shifts (
                id, profile_id, profile_name_snapshot, clock_in_utc, clock_out_utc,
                timezone_offset_mins, status, hourly_rate_snapshot,
                currency_code_snapshot, currency_symbol_snapshot, currency_minor_units_snapshot,
                regular_daily_hours_snapshot, overtime_multiplier_snapshot,
                notes, entry_source, is_corrected, last_correction_reason, corrected_at_utc,
                created_at, updated_at, payout_id, paid_at_utc
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22)
             ON CONFLICT(id) DO UPDATE SET
                clock_in_utc = excluded.clock_in_utc,
                clock_out_utc = excluded.clock_out_utc,
                status = excluded.status,
                notes = excluded.notes,
                entry_source = excluded.entry_source,
                is_corrected = excluded.is_corrected,
                last_correction_reason = excluded.last_correction_reason,
                corrected_at_utc = excluded.corrected_at_utc,
                updated_at = excluded.updated_at,
                payout_id = excluded.payout_id,
                paid_at_utc = excluded.paid_at_utc",
            params![
                shift.id.to_string(),
                shift.profile_id.to_string(),
                shift.profile_name_snapshot,
                shift.clock_in_utc.to_rfc3339(),
                shift.clock_out_utc.map(|d| d.to_rfc3339()),
                shift.timezone_offset_mins,
                shift.status.as_str(),
                shift.rate_snapshot.hourly_rate.to_string(),
                shift.rate_snapshot.currency.code,
                shift.rate_snapshot.currency.symbol,
                shift.rate_snapshot.currency.minor_units,
                shift.rate_snapshot.regular_daily_hours.to_string(),
                shift.rate_snapshot.overtime_multiplier.to_string(),
                shift.notes,
                shift.entry_source.as_str(),
                if shift.is_corrected { 1 } else { 0 },
                shift.last_correction_reason,
                shift.corrected_at_utc.map(|d| d.to_rfc3339()),
                shift.created_at.to_rfc3339(),
                shift.updated_at.to_rfc3339(),
                shift.payout_id.map(|id| id.to_string()),
                shift.paid_at_utc.map(|d| d.to_rfc3339()),
            ],
        )
        .map_err(map_sql_err)?;

        tx.execute(
            "DELETE FROM shift_breaks WHERE shift_id = ?1",
            [shift.id.to_string()],
        )
        .map_err(map_sql_err)?;

        for brk in &shift.breaks {
            tx.execute(
                "INSERT INTO shift_breaks (id, shift_id, start_utc, end_utc, is_paid)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    brk.id.to_string(),
                    brk.shift_id.to_string(),
                    brk.start_utc.to_rfc3339(),
                    brk.end_utc.map(|d| d.to_rfc3339()),
                    if brk.is_paid { 1 } else { 0 },
                ],
            )
            .map_err(map_sql_err)?;
        }

        tx.commit().map_err(map_sql_err)?;
        Ok(())
    }

    fn delete_shift(&self, id: Uuid) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute("DELETE FROM shifts WHERE id = ?1", [id.to_string()])
            .map_err(map_sql_err)?;
        Ok(())
    }

    fn has_overlapping_shift(
        &self,
        start_utc: DateTime<Utc>,
        end_utc: DateTime<Utc>,
        exclude_id: Option<Uuid>,
        now_utc: DateTime<Utc>,
    ) -> DomainResult<bool> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let mut stmt = conn
            .prepare("SELECT id, clock_in_utc, clock_out_utc FROM shifts")
            .map_err(map_sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(map_sql_err)?;

        for row in rows {
            let (id_s, in_s, out_s) = row.map_err(map_sql_err)?;
            let row_id = parse_uuid(&id_s)?;
            if exclude_id == Some(row_id) {
                continue;
            }
            let row_in = parse_dt(&in_s)?;
            let row_out = out_s.as_deref().map(parse_dt).transpose()?.unwrap_or(now_utc);
            if start_utc < row_out && end_utc > row_in {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl AuditRepository for SqliteRepositorySuite {
    fn append(&self, entry: &AuditLogEntry) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO audit_logs (id, entity_type, entity_id, action, payload_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry.id.to_string(),
                entry.entity_type,
                entry.entity_id,
                entry.action,
                entry.payload_json,
                entry.created_at.to_rfc3339(),
            ],
        )
        .map_err(map_sql_err)?;
        Ok(())
    }

    fn count(&self) -> DomainResult<usize> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0))
            .map_err(map_sql_err)?;
        Ok(count.max(0) as usize)
    }
}

impl SqliteRepositorySuite {
    fn row_to_payout(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<PaycheckPayout, DomainError>> {
        let id_s: String = row.get(0)?;
        let profile_id_s: String = row.get(1)?;
        let profile_name: String = row.get(2)?;
        let currency_code: String = row.get(3)?;
        let currency_symbol: String = row.get(4)?;
        let period_label: String = row.get(5)?;
        let filter_preset: String = row.get(6)?;
        let date_from: Option<String> = row.get(7)?;
        let date_to: Option<String> = row.get(8)?;
        let note: String = row.get(9)?;
        let shift_count: u32 = row.get(10)?;
        let net_worked_seconds: i64 = row.get(11)?;
        let regular_seconds: i64 = row.get(12)?;
        let overtime_seconds: i64 = row.get(13)?;
        let regular_pay_s: String = row.get(14)?;
        let overtime_pay_s: String = row.get(15)?;
        let total_pay_s: String = row.get(16)?;
        let paid_at_s: String = row.get(17)?;
        let created_s: String = row.get(18)?;

        Ok((|| {
            Ok(PaycheckPayout {
                id: parse_uuid(&id_s)?,
                profile_id: parse_uuid(&profile_id_s)?,
                profile_name,
                currency_code,
                currency_symbol,
                period_label,
                filter_preset,
                date_from,
                date_to,
                note,
                shift_count,
                net_worked_seconds,
                regular_seconds,
                overtime_seconds,
                regular_pay: parse_dec(&regular_pay_s)?,
                overtime_pay: parse_dec(&overtime_pay_s)?,
                total_pay: parse_dec(&total_pay_s)?,
                paid_at_utc: parse_dt(&paid_at_s)?,
                created_at: parse_dt(&created_s)?,
            })
        })())
    }
}

impl PayoutRepository for SqliteRepositorySuite {
    fn save_payout(&self, payout: &PaycheckPayout) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO paycheck_payouts (
                id, profile_id, profile_name, currency_code, currency_symbol,
                period_label, filter_preset, date_from, date_to, note,
                shift_count, net_worked_seconds, regular_seconds, overtime_seconds,
                regular_pay, overtime_pay, total_pay, paid_at_utc, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
             ON CONFLICT(id) DO UPDATE SET
                note = excluded.note",
            params![
                payout.id.to_string(),
                payout.profile_id.to_string(),
                payout.profile_name,
                payout.currency_code,
                payout.currency_symbol,
                payout.period_label,
                payout.filter_preset,
                payout.date_from,
                payout.date_to,
                payout.note,
                payout.shift_count,
                payout.net_worked_seconds,
                payout.regular_seconds,
                payout.overtime_seconds,
                payout.regular_pay.to_string(),
                payout.overtime_pay.to_string(),
                payout.total_pay.to_string(),
                payout.paid_at_utc.to_rfc3339(),
                payout.created_at.to_rfc3339(),
            ],
        )
        .map_err(map_sql_err)?;
        Ok(())
    }

    fn get_payout(&self, id: Uuid) -> DomainResult<Option<PaycheckPayout>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let res = conn
            .query_row(
                "SELECT id, profile_id, profile_name, currency_code, currency_symbol,
                        period_label, filter_preset, date_from, date_to, note,
                        shift_count, net_worked_seconds, regular_seconds, overtime_seconds,
                        regular_pay, overtime_pay, total_pay, paid_at_utc, created_at
                 FROM paycheck_payouts
                 WHERE id = ?1",
                [id.to_string()],
                Self::row_to_payout,
            )
            .optional()
            .map_err(map_sql_err)?;

        match res {
            Some(inner) => Ok(Some(inner?)),
            None => Ok(None),
        }
    }

    fn list_payouts_for_profile(&self, profile_id: Uuid) -> DomainResult<Vec<PaycheckPayout>> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, profile_id, profile_name, currency_code, currency_symbol,
                        period_label, filter_preset, date_from, date_to, note,
                        shift_count, net_worked_seconds, regular_seconds, overtime_seconds,
                        regular_pay, overtime_pay, total_pay, paid_at_utc, created_at
                 FROM paycheck_payouts
                 WHERE profile_id = ?1
                 ORDER BY paid_at_utc DESC",
            )
            .map_err(map_sql_err)?;

        let rows = stmt
            .query_map([profile_id.to_string()], Self::row_to_payout)
            .map_err(map_sql_err)?;

        let mut list = Vec::new();
        for row in rows {
            list.push(row.map_err(map_sql_err)??);
        }
        Ok(list)
    }

    fn delete_payout(&self, id: Uuid) -> DomainResult<()> {
        let conn = self.db.conn.lock().map_err(|_| DomainError::Storage("DB lock poisoned".into()))?;
        conn.execute(
            "DELETE FROM paycheck_payouts WHERE id = ?1",
            [id.to_string()],
        )
        .map_err(map_sql_err)?;
        Ok(())
    }
}
