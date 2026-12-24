use chrono::Utc;
use rusqlite::Connection;
use shiftpay_domain::error::{DomainError, DomainResult};

struct Migration {
    version: u32,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "V001__foundation",
        sql: include_str!("../migrations/V001__foundation.sql"),
    },
    Migration {
        version: 2,
        name: "V002__attendance_corrections",
        sql: include_str!("../migrations/V002__attendance_corrections.sql"),
    },
    Migration {
        version: 3,
        name: "V003__paycheck_payouts",
        sql: include_str!("../migrations/V003__paycheck_payouts.sql"),
    },
];

pub fn run_migrations(conn: &Connection) -> DomainResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )
    .map_err(|e| DomainError::Storage(format!("Failed to initialize schema_migrations: {e}")))?;

    for migration in MIGRATIONS {
        let already_applied: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
                [migration.version],
                |row| row.get(0),
            )
            .map_err(|e| DomainError::Storage(format!("Migration check failed: {e}")))?;

        if already_applied == 0 {
            conn.execute_batch(migration.sql).map_err(|e| {
                DomainError::Storage(format!("Migration {} failed: {e}", migration.name))
            })?;
            conn.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![migration.version, migration.name, Utc::now().to_rfc3339()],
            )
            .map_err(|e| DomainError::Storage(format!("Failed to record migration: {e}")))?;
        }
    }

    Ok(())
}
