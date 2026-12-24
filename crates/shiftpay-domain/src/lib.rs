pub mod audit;
pub mod calculator;
pub mod error;
pub mod money;
pub mod payout;
pub mod profile;
pub mod repositories;
pub mod settings;
pub mod shift;

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    use crate::calculator::calculate_shift_earnings;
    use crate::money::{format_money, CurrencyConfig};
    use crate::profile::{NewWorkProfileParams, WorkProfile};
    use crate::shift::ShiftRecord;

    fn sample_profile(currency: CurrencyConfig, rate: &str) -> WorkProfile {
        WorkProfile::create(NewWorkProfileParams {
            name: "Night Barista".into(),
            role_title: "Lead".into(),
            currency,
            hourly_rate: Decimal::from_str(rate).unwrap(),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 30,
            accent_tag: "sun".into(),
            now_utc: Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap(),
        })
        .unwrap()
    }

    #[test]
    fn validates_profile_inputs() {
        let usd = CurrencyConfig::new("usd", "$", 2).unwrap();
        let bad = WorkProfile::create(NewWorkProfileParams {
            name: "   ".into(),
            role_title: "".into(),
            currency: usd.clone(),
            hourly_rate: Decimal::from(15),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 0,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        });
        assert!(bad.is_err());

        let zero_rate = WorkProfile::create(NewWorkProfileParams {
            name: "Cafe".into(),
            role_title: "".into(),
            currency: usd,
            hourly_rate: Decimal::ZERO,
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 0,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        });
        assert!(zero_rate.is_err());
    }

    #[test]
    fn formats_money_with_half_up_and_zero_decimal_currencies() {
        let php = CurrencyConfig::new("PHP", "₱", 2).unwrap();
        assert_eq!(
            format_money(Decimal::from_str("1234.565").unwrap(), &php),
            "₱1,234.57"
        );

        let jpy = CurrencyConfig::new("JPY", "¥", 0).unwrap();
        assert_eq!(
            format_money(Decimal::from_str("1500.5").unwrap(), &jpy),
            "¥1,501"
        );
    }

    #[test]
    fn calculates_overnight_shift_with_paid_and_unpaid_breaks_and_overtime() {
        let php = CurrencyConfig::new("PHP", "₱", 2).unwrap();
        let profile = sample_profile(php, "125.50");

        // Clock in at 22:00 UTC on Dec 1
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 22, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 480, "Overnight".into());

        // 30-min unpaid break 01:00 -> 01:30 UTC Dec 2
        shift
            .start_break(Utc.with_ymd_and_hms(2026, 12, 2, 1, 0, 0).unwrap(), false)
            .unwrap();
        shift
            .end_break(Utc.with_ymd_and_hms(2026, 12, 2, 1, 30, 0).unwrap())
            .unwrap();

        // 15-min paid break 04:00 -> 04:15 UTC Dec 2
        shift
            .start_break(Utc.with_ymd_and_hms(2026, 12, 2, 4, 0, 0).unwrap(), true)
            .unwrap();
        shift
            .end_break(Utc.with_ymd_and_hms(2026, 12, 2, 4, 15, 0).unwrap())
            .unwrap();

        // Clock out at 07:30 UTC Dec 2 (gross 9.5h, unpaid break 0.5h => net 9.0h: 8h reg + 1h OT)
        let t_out = Utc.with_ymd_and_hms(2026, 12, 2, 7, 30, 0).unwrap();
        shift.clock_out(t_out, None).unwrap();

        let breakdown = calculate_shift_earnings(&shift, t_out);
        assert_eq!(breakdown.worked_seconds, 9 * 3600);
        assert_eq!(breakdown.unpaid_break_seconds, 1800);
        assert_eq!(breakdown.paid_break_seconds, 900);
        assert_eq!(breakdown.regular_seconds, 8 * 3600);
        assert_eq!(breakdown.overtime_seconds, 3600);
        // 8 * 125.50 = 1004.00; 1 * 125.50 * 1.5 = 188.25; total = 1192.25
        assert_eq!(breakdown.regular_pay, Decimal::from_str("1004.00").unwrap());
        assert_eq!(breakdown.overtime_pay, Decimal::from_str("188.25").unwrap());
        assert_eq!(breakdown.total_pay, Decimal::from_str("1192.25").unwrap());
    }

    #[test]
    fn preserves_historical_rate_snapshot_when_profile_changes() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let mut profile = sample_profile(usd, "20.00");

        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 0, "".into());
        let t1 = Utc.with_ymd_and_hms(2026, 12, 1, 13, 0, 0).unwrap();
        shift.clock_out(t1, None).unwrap();

        // Mutate profile rate later
        profile.hourly_rate = Decimal::from(50);

        let breakdown = calculate_shift_earnings(&shift, t1);
        assert_eq!(breakdown.total_pay, Decimal::from_str("80.00").unwrap());
    }

    #[test]
    fn currency_validation_rejects_invalid_inputs() {
        assert!(CurrencyConfig::new("", "$", 2).is_err());
        assert!(CurrencyConfig::new("TOOLONGCODE", "$", 2).is_err());
        assert!(CurrencyConfig::new("USD", "", 2).is_err());
        assert!(CurrencyConfig::new("USD", "$", 5).is_err());
        assert!(CurrencyConfig::presets().len() >= 8);
    }

    #[test]
    fn validates_profile_regular_hours_and_overtime_multiplier() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let bad_hours = WorkProfile::create(NewWorkProfileParams {
            name: "Cafe".into(),
            role_title: "".into(),
            currency: usd.clone(),
            hourly_rate: Decimal::from(15),
            regular_daily_hours: Decimal::from(25),
            overtime_multiplier: Decimal::from_str("1.5").unwrap(),
            default_unpaid_break_mins: 0,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        });
        assert!(bad_hours.is_err());

        let bad_ot = WorkProfile::create(NewWorkProfileParams {
            name: "Cafe".into(),
            role_title: "".into(),
            currency: usd,
            hourly_rate: Decimal::from(15),
            regular_daily_hours: Decimal::from(8),
            overtime_multiplier: Decimal::from_str("0.9").unwrap(),
            default_unpaid_break_mins: 0,
            accent_tag: "sun".into(),
            now_utc: Utc::now(),
        });
        assert!(bad_ot.is_err());
    }

    #[test]
    fn fractional_decimal_rate_and_exact_minutes_precision() {
        let eur = CurrencyConfig::new("EUR", "€", 2).unwrap();
        let profile = sample_profile(eur.clone(), "17.375");
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 60, "".into());
        // 2h 30m = 2.5h * 17.375 = 43.4375 -> half-up 43.44
        let t1 = Utc.with_ymd_and_hms(2026, 12, 1, 11, 30, 0).unwrap();
        shift.clock_out(t1, None).unwrap();

        let breakdown = calculate_shift_earnings(&shift, t1);
        assert_eq!(breakdown.total_pay, Decimal::from_str("43.44").unwrap());
        assert_eq!(format_money(breakdown.total_pay, &eur), "€43.44");
    }

    #[test]
    fn ongoing_unpaid_break_is_deducted_authoritatively_while_active() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let profile = sample_profile(usd, "20.00");
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 0, "".into());
        shift
            .start_break(Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0).unwrap(), false)
            .unwrap();

        // At 10:30 UTC, 2.5h elapsed, 0.5h unpaid break => 2.0h worked => $40.00
        let now = Utc.with_ymd_and_hms(2026, 12, 1, 10, 30, 0).unwrap();
        let breakdown = calculate_shift_earnings(&shift, now);
        assert_eq!(breakdown.worked_seconds, 2 * 3600);
        assert_eq!(breakdown.unpaid_break_seconds, 1800);
        assert_eq!(breakdown.total_pay, Decimal::from_str("40.00").unwrap());
    }

    #[test]
    fn clock_out_closes_open_break_automatically_and_rejects_double_clock_out() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let profile = sample_profile(usd, "20.00");
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 0, "".into());
        shift
            .start_break(Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0).unwrap(), false)
            .unwrap();

        let t1 = Utc.with_ymd_and_hms(2026, 12, 1, 10, 30, 0).unwrap();
        shift.clock_out(t1, Some("Ended on break".into())).unwrap();
        assert_eq!(shift.breaks[0].end_utc, Some(t1));
        assert!(shift.clock_out(t1, None).is_err());
    }

    #[test]
    fn invalid_break_transitions_return_errors() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let profile = sample_profile(usd, "20.00");
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap();
        let mut shift = ShiftRecord::clock_in(&profile, t0, 0, "".into());

        // Cannot end break before starting one
        assert!(shift.end_break(t0).is_err());
        // Cannot start break before clock_in
        assert!(shift
            .start_break(Utc.with_ymd_and_hms(2026, 12, 1, 7, 59, 0).unwrap(), false)
            .is_err());
    }

    #[test]
    fn manual_shift_validation_and_overnight_timezone_detection() {
        let php = CurrencyConfig::new("PHP", "₱", 2).unwrap();
        let profile = sample_profile(php, "150.00");

        // 22:00 UTC+8 Dec 5 = 14:00 UTC Dec 5; 06:30 UTC+8 Dec 6 = 22:30 UTC Dec 5
        let t_in = Utc.with_ymd_and_hms(2026, 12, 5, 14, 0, 0).unwrap();
        let t_out = Utc.with_ymd_and_hms(2026, 12, 5, 22, 30, 0).unwrap();

        let shift = ShiftRecord::create_manual(
            &profile,
            t_in,
            t_out,
            480,
            30,
            15,
            "Graveyard".into(),
            "Forgot to punch".into(),
            t_out,
        )
        .unwrap();

        assert!(shift.is_overnight(t_out));
        let bd = calculate_shift_earnings(&shift, t_out);
        assert_eq!(bd.worked_seconds, 8 * 3600);
        assert_eq!(bd.total_pay, Decimal::from_str("1200.00").unwrap());

        // Reject clock_out <= clock_in
        assert!(ShiftRecord::create_manual(
            &profile,
            t_in,
            t_in,
            480,
            0,
            0,
            "".into(),
            "".into(),
            t_in,
        )
        .is_err());

        // Reject break >= shift duration
        assert!(ShiftRecord::create_manual(
            &profile,
            t_in,
            t_in + chrono::Duration::minutes(30),
            480,
            30,
            0,
            "".into(),
            "".into(),
            t_out,
        )
        .is_err());
    }

    #[test]
    fn attendance_correction_preserves_rate_snapshot_and_updates_audit_fields() {
        let usd = CurrencyConfig::new("USD", "$", 2).unwrap();
        let mut profile = sample_profile(usd, "20.00");
        let t_in = Utc.with_ymd_and_hms(2026, 12, 5, 9, 0, 0).unwrap();
        let t_out = Utc.with_ymd_and_hms(2026, 12, 5, 17, 0, 0).unwrap();

        let mut shift = ShiftRecord::clock_in(&profile, t_in, 0, "".into());
        shift.clock_out(t_out, None).unwrap();

        // Raise profile rate later — correction must still use $20.00 snapshot
        profile.hourly_rate = Decimal::from(45);

        let corrected_out = Utc.with_ymd_and_hms(2026, 12, 5, 18, 30, 0).unwrap();
        shift
            .apply_correction(
                t_in,
                corrected_out,
                30,
                0,
                "Stayed late".into(),
                "Forgot clock out".into(),
                corrected_out,
            )
            .unwrap();

        assert!(shift.is_corrected);
        assert_eq!(shift.last_correction_reason, "Forgot clock out");
        let bd = calculate_shift_earnings(&shift, corrected_out);
        // 9.5h gross - 0.5h break = 9h net => 8*20 + 1*30 = $190.00
        assert_eq!(bd.total_pay, Decimal::from_str("190.00").unwrap());
    }
}
