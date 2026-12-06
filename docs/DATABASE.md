# ShiftPay Database Schema

ShiftPay uses **SQLite** (bundled via `rusqlite`) stored at `<app_files_dir>/shiftpay.db` with:
- `PRAGMA journal_mode = WAL;`
- `PRAGMA foreign_keys = ON;`
- `PRAGMA synchronous = NORMAL;`

## Migrations
Migrations are embedded in `crates/shiftpay-data/migrations/` and tracked in `schema_migrations`.

### `V001__foundation.sql`
- `app_settings`: Singleton row (`id = 1`) storing `theme` (`light` | `dark` | `system`), `onboarding_completed`, and `active_profile_id`.
- `work_profiles`: Job profiles with `currency_code`, `currency_symbol`, `currency_minor_units`, `hourly_rate` (`TEXT`), `regular_daily_hours` (`TEXT`), `overtime_multiplier` (`TEXT`), and `default_unpaid_break_mins`.
- `shifts`: Persisted shift records with `clock_in_utc`, `clock_out_utc`, `timezone_offset_mins`, `status` (`active` | `on_break` | `completed`), and immutable `*_snapshot` rate columns.
- `shift_breaks`: Break intervals (`start_utc`, `end_utc`, `is_paid`) with `ON DELETE CASCADE` to `shifts(id)`.
- `audit_logs`: Append-only audit trail for profile creation, clock-in, break start/end, clock-out, manual shift creation, attendance corrections, and shift deletions.

### `V002__attendance_corrections.sql`
Adds attendance provenance and correction audit columns to `shifts`:
- `entry_source` (`'live'` | `'manual'`)
- `is_corrected` (`0` | `1`)
- `last_correction_reason` (`TEXT`)
- `corrected_at_utc` (`TEXT` RFC3339 timestamp)
