ALTER TABLE shifts ADD COLUMN entry_source TEXT NOT NULL DEFAULT 'live';
ALTER TABLE shifts ADD COLUMN is_corrected INTEGER NOT NULL DEFAULT 0;
ALTER TABLE shifts ADD COLUMN last_correction_reason TEXT NOT NULL DEFAULT '';
ALTER TABLE shifts ADD COLUMN corrected_at_utc TEXT;
