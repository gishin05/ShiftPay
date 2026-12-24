CREATE TABLE IF NOT EXISTS paycheck_payouts (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL,
    profile_name TEXT NOT NULL,
    currency_code TEXT NOT NULL,
    currency_symbol TEXT NOT NULL,
    period_label TEXT NOT NULL,
    filter_preset TEXT NOT NULL,
    date_from TEXT,
    date_to TEXT,
    note TEXT NOT NULL DEFAULT '',
    shift_count INTEGER NOT NULL,
    net_worked_seconds INTEGER NOT NULL,
    regular_seconds INTEGER NOT NULL,
    overtime_seconds INTEGER NOT NULL,
    regular_pay TEXT NOT NULL,
    overtime_pay TEXT NOT NULL,
    total_pay TEXT NOT NULL,
    paid_at_utc TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_payouts_profile_paid
    ON paycheck_payouts(profile_id, paid_at_utc DESC);

ALTER TABLE shifts ADD COLUMN payout_id TEXT;
ALTER TABLE shifts ADD COLUMN paid_at_utc TEXT;

CREATE INDEX IF NOT EXISTS idx_shifts_payout_id
    ON shifts(payout_id);
