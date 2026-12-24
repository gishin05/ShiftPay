pub mod database;
pub mod migrations;
pub mod sqlite_repos;

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use rust_decimal::Decimal;
    use shiftpay_domain::audit::AuditLogEntry;
    use shiftpay_domain::money::CurrencyConfig;
    use shiftpay_domain::profile::{NewWorkProfileParams, WorkProfile};
    use shiftpay_domain::repositories::{
        AuditRepository, SettingsRepository, ShiftRepository, WorkProfileRepository,
    };
    use shiftpay_domain::settings::ThemePreference;
    use shiftpay_domain::shift::ShiftRecord;
    use std::str::FromStr;

    use crate::database::SqliteDatabase;
    use crate::migrations::run_migrations;
    use crate::sqlite_repos::SqliteRepositorySuite;

    #[test]
    fn sqlite_migrations_are_idempotent_and_persist_full_shift_lifecycle() {
        let db = SqliteDatabase::open_in_memory().unwrap();
        {
            let conn = db.conn.lock().unwrap();
            run_migrations(&conn).unwrap();
        }
        let repos = SqliteRepositorySuite::new(db);

        let profile = WorkProfile::create(NewWorkProfileParams {
            name: "Hospitality Crew".into(),
            role_title: "Server".into(),
            currency: CurrencyConfig::new("PHP", "₱", 2).unwrap(),
            hourly_rate: Decimal::from_str("145.75").unwrap(),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.3").unwrap(),
            default_unpaid_break_mins: 30,
            accent_tag: "mint".into(),
            now_utc: Utc::now(),
        })
        .unwrap();
        repos.save_profile(&profile).unwrap();

        let mut settings = repos.get_settings().unwrap();
        settings.theme = ThemePreference::Dark;
        settings.onboarding_completed = true;
        settings.active_profile_id = Some(profile.id);
        repos.save_settings(&settings).unwrap();

        let reloaded_settings = repos.get_settings().unwrap();
        assert_eq!(reloaded_settings.theme, ThemePreference::Dark);
        assert!(reloaded_settings.onboarding_completed);
        assert_eq!(reloaded_settings.active_profile_id, Some(profile.id));

        let mut shift = ShiftRecord::clock_in(&profile, Utc::now(), 480, "Test shift".into());
        shift.start_break(Utc::now(), false).unwrap();
        repos.save_shift(&shift).unwrap();

        let active = repos.get_active_shift().unwrap().unwrap();
        assert_eq!(active.breaks.len(), 1);
        assert_eq!(active.rate_snapshot.hourly_rate, Decimal::from_str("145.75").unwrap());

        shift.clock_out(Utc::now(), Some("Done".into())).unwrap();
        repos.save_shift(&shift).unwrap();
        assert!(repos.get_active_shift().unwrap().is_none());
        assert_eq!(repos.list_completed_shifts(10).unwrap().len(), 1);

        repos
            .append(&AuditLogEntry::new(
                "shift",
                shift.id.to_string(),
                "clock_out",
                "{}",
                Utc::now(),
            ))
            .unwrap();
        assert_eq!(repos.count().unwrap(), 1);
    }

    #[test]
    fn sqlite_preserves_multiple_profiles_and_historical_rate_snapshots() {
        let db = SqliteDatabase::open_in_memory().unwrap();
        let repos = SqliteRepositorySuite::new(db);

        let mut p1 = WorkProfile::create(NewWorkProfileParams {
            name: "Day Shift".into(),
            role_title: "Cashier".into(),
            currency: CurrencyConfig::new("USD", "$", 2).unwrap(),
            hourly_rate: Decimal::from_str("16.00").unwrap(),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 30,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        })
        .unwrap();
        repos.save_profile(&p1).unwrap();

        let mut shift = ShiftRecord::clock_in(&p1, Utc::now(), 0, "".into());
        shift.clock_out(Utc::now(), None).unwrap();
        repos.save_shift(&shift).unwrap();

        // Update profile rate in SQLite
        p1.hourly_rate = Decimal::from_str("25.00").unwrap();
        repos.save_profile(&p1).unwrap();

        let completed = repos.list_completed_shifts(10).unwrap();
        assert_eq!(completed.len(), 1);
        assert_eq!(
            completed[0].rate_snapshot.hourly_rate,
            Decimal::from_str("16.00").unwrap()
        );
        assert_eq!(
            repos.get_profile(p1.id).unwrap().unwrap().hourly_rate,
            Decimal::from_str("25.00").unwrap()
        );
    }

    #[test]
    fn sqlite_file_persistence_reopens_cleanly() {
        let db_path = std::env::temp_dir().join(format!("shiftpay_test_{}.db", uuid::Uuid::new_v4()));
        let profile_id = {
            let db = SqliteDatabase::open_path(&db_path).unwrap();
            let repos = SqliteRepositorySuite::new(db);
            let p = WorkProfile::create(NewWorkProfileParams {
                name: "File Test Job".into(),
                role_title: "".into(),
                currency: CurrencyConfig::new("USD", "$", 2).unwrap(),
                hourly_rate: Decimal::from_str("19.25").unwrap(),
                regular_daily_hours: Decimal::from(8),
                overtime_multiplier: Decimal::from_str("1.5").unwrap(),
                default_unpaid_break_mins: 0,
                accent_tag: "sun".into(),
                now_utc: Utc::now(),
            })
            .unwrap();
            repos.save_profile(&p).unwrap();
            let mut s = ShiftRecord::clock_in(&p, Utc::now(), 0, "".into());
            s.clock_out(Utc::now(), None).unwrap();
            repos.save_shift(&s).unwrap();
            p.id
        };

        let reopened_db = SqliteDatabase::open_path(&db_path).unwrap();
        let reopened_repos = SqliteRepositorySuite::new(reopened_db);
        assert!(reopened_repos.get_profile(profile_id).unwrap().is_some());
        assert_eq!(reopened_repos.list_completed_shifts(10).unwrap().len(), 1);
        let _ = std::fs::remove_file(&db_path);
        let _ = std::fs::remove_file(db_path.with_extension("db-wal"));
        let _ = std::fs::remove_file(db_path.with_extension("db-shm"));
    }

    #[test]
    fn sqlite_v002_persists_corrections_and_cascades_delete() {
        let db = SqliteDatabase::open_in_memory().unwrap();
        let repos = SqliteRepositorySuite::new(db);
        let p = WorkProfile::create(NewWorkProfileParams {
            name: "Night Guard".into(),
            role_title: "".into(),
            currency: CurrencyConfig::new("USD", "$", 2).unwrap(),
            hourly_rate: Decimal::from(20),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 30,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        })
        .unwrap();
        repos.save_profile(&p).unwrap();

        let t_in = Utc::now() - chrono::Duration::hours(9);
        let t_out = Utc::now() - chrono::Duration::hours(1);
        let mut shift = ShiftRecord::create_manual(
            &p,
            t_in,
            t_out,
            0,
            30,
            0,
            "Initial".into(),
            "Missed punch".into(),
            Utc::now(),
        )
        .unwrap();
        repos.save_shift(&shift).unwrap();

        shift
            .apply_correction(
                t_in,
                t_out + chrono::Duration::minutes(30),
                30,
                0,
                "Updated".into(),
                "Stayed extra 30m".into(),
                Utc::now(),
            )
            .unwrap();
        repos.save_shift(&shift).unwrap();

        let loaded = repos.get_shift(shift.id).unwrap().unwrap();
        assert!(loaded.is_corrected);
        assert_eq!(loaded.last_correction_reason, "Stayed extra 30m");
        assert!(repos
            .has_overlapping_shift(t_in + chrono::Duration::hours(1), t_out, None, Utc::now())
            .unwrap());
        assert!(!repos
            .has_overlapping_shift(t_in + chrono::Duration::hours(1), t_out, Some(shift.id), Utc::now())
            .unwrap());

        repos.delete_shift(shift.id).unwrap();
        assert!(repos.get_shift(shift.id).unwrap().is_none());
    }

    #[test]
    fn persists_paycheck_payout_and_shift_paid_links() {
        use chrono::TimeZone;
        use shiftpay_domain::payout::PaycheckPayout;
        use shiftpay_domain::repositories::PayoutRepository;

        let db = SqliteDatabase::open_in_memory().unwrap();
        let repos = SqliteRepositorySuite::new(db);
        let now = Utc::now();
        let profile = WorkProfile::create(NewWorkProfileParams {
            name: "Delivery".into(),
            role_title: "Rider".into(),
            currency: CurrencyConfig::new("PHP", "₱", 2).unwrap(),
            hourly_rate: Decimal::from(150),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.25").unwrap(),
            default_unpaid_break_mins: 30,
            accent_tag: "mint".into(),
            now_utc: now,
        })
        .unwrap();
        repos.save_profile(&profile).unwrap();

        let t_in = Utc.with_ymd_and_hms(2026, 12, 5, 1, 0, 0).unwrap();
        let t_out = Utc.with_ymd_and_hms(2026, 12, 5, 9, 0, 0).unwrap();
        let mut shift = ShiftRecord::create_manual(
            &profile,
            t_in,
            t_out,
            480,
            0,
            0,
            "Cutoff shift".into(),
            "Manual entry".into(),
            Utc::now(),
        )
        .unwrap();

        let payout_id = uuid::Uuid::new_v4();
        let paid_at = Utc::now();
        shift.mark_paid(payout_id, paid_at).unwrap();
        repos.save_shift(&shift).unwrap();

        let payout = PaycheckPayout {
            id: payout_id,
            profile_id: profile.id,
            profile_name: profile.name.clone(),
            currency_code: "PHP".into(),
            currency_symbol: "₱".into(),
            period_label: "Dec 01, 2026 – Dec 15, 2026".into(),
            filter_preset: "first_half".into(),
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-15".into()),
            note: "Dec 15 Payroll".into(),
            shift_count: 1,
            net_worked_seconds: 28800,
            regular_seconds: 28800,
            overtime_seconds: 0,
            regular_pay: Decimal::from(1200),
            overtime_pay: Decimal::ZERO,
            total_pay: Decimal::from(1200),
            paid_at_utc: paid_at,
            created_at: paid_at,
        };
        repos.save_payout(&payout).unwrap();

        let loaded_shift = repos.get_shift(shift.id).unwrap().unwrap();
        assert_eq!(loaded_shift.payout_id, Some(payout_id));
        assert!(loaded_shift.is_paid());

        let payouts = repos.list_payouts_for_profile(profile.id).unwrap();
        assert_eq!(payouts.len(), 1);
        assert_eq!(payouts[0].note, "Dec 15 Payroll");

        shift.unmark_paid(Utc::now());
        repos.save_shift(&shift).unwrap();
        repos.delete_payout(payout_id).unwrap();

        let unmarked_shift = repos.get_shift(shift.id).unwrap().unwrap();
        assert!(!unmarked_shift.is_paid());
        assert!(repos.list_payouts_for_profile(profile.id).unwrap().is_empty());
    }
}
