use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use shiftpay_domain::error::{DomainError, DomainResult};

use crate::migrations::run_migrations;

#[derive(Clone)]
pub struct SqliteDatabase {
    pub(crate) conn: Arc<Mutex<Connection>>,
}

impl SqliteDatabase {
    pub fn open_path(path: impl AsRef<Path>) -> DomainResult<Self> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    DomainError::Storage(format!("Failed to create database directory: {e}"))
                })?;
            }
        }
        let conn = Connection::open(path)
            .map_err(|e| DomainError::Storage(format!("Failed to open SQLite database: {e}")))?;
        Self::configure_and_migrate(conn)
    }

    pub fn open_in_memory() -> DomainResult<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| DomainError::Storage(format!("Failed to open in-memory SQLite: {e}")))?;
        Self::configure_and_migrate(conn)
    }

    fn configure_and_migrate(conn: Connection) -> DomainResult<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(|e| DomainError::Storage(format!("Failed to set SQLite pragmas: {e}")))?;

        run_migrations(&conn)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
}
