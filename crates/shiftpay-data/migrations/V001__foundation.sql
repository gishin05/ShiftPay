CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    theme TEXT NOT NULL DEFAULT 'system',
    onboarding_completed INTEGER NOT NULL DEFAULT 0,
    active_profile_id TEXT
);

INSERT OR IGNORE INTO app_settings (id, theme, onboarding_completed, active_profile_id)
VALUES (1, 'system', 0, NULL);

CREATE TABLE IF NOT EXISTS work_profiles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    role_title TEXT NOT NULL DEFAULT '',
    currency_code TEXT NOT NULL,
    currency_symbol TEXT NOT NULL,
    currency_minor_units INTEGER NOT NULL,
    hourly_rate TEXT NOT NULL,
    regular_daily_hours TEXT NOT NULL,
    overtime_multiplier TEXT NOT NULL,
    default_unpaid_break_mins INTEGER NOT NULL DEFAULT 0,
    accent_tag TEXT NOT NULL DEFAULT 'sun',
    is_archived INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS shifts (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL,
    profile_name_snapshot TEXT NOT NULL,
    clock_in_utc TEXT NOT NULL,
    clock_out_utc TEXT,
    timezone_offset_mins INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL,
    hourly_rate_snapshot TEXT NOT NULL,
    currency_code_snapshot TEXT NOT NULL,
    currency_symbol_snapshot TEXT NOT NULL,
    currency_minor_units_snapshot INTEGER NOT NULL,
    regular_daily_hours_snapshot TEXT NOT NULL,
    overtime_multiplier_snapshot TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (profile_id) REFERENCES work_profiles(id)
);

CREATE INDEX IF NOT EXISTS idx_shifts_clock_in ON shifts(clock_in_utc DESC);
CREATE INDEX IF NOT EXISTS idx_shifts_status ON shifts(status);

CREATE TABLE IF NOT EXISTS shift_breaks (
    id TEXT PRIMARY KEY,
    shift_id TEXT NOT NULL,
    start_utc TEXT NOT NULL,
    end_utc TEXT,
    is_paid INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (shift_id) REFERENCES shifts(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_shift_breaks_shift_id ON shift_breaks(shift_id);

CREATE TABLE IF NOT EXISTS audit_logs (
    id TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    action TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_logs_created_at ON audit_logs(created_at DESC);
