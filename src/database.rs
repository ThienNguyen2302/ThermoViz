use std::path::{Path, PathBuf};

use directories::BaseDirs;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use thiserror::Error;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::{Dataset, DatasetError};

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("SQLite operation failed: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON operation failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("dataset operation failed: {0}")]
    Dataset(#[from] DatasetError),
    #[error("could not determine the user's home directory")]
    HomeDirectory,
    #[error("timestamp formatting failed: {0}")]
    Timestamp(#[from] time::error::Format),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub id: i64,
    pub timestamp: String,
    pub description: Option<String>,
    pub file_path: Option<String>,
    pub dataset: Dataset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSummary {
    pub id: i64,
    pub timestamp: String,
    pub description: Option<String>,
    pub file_path: Option<String>,
    pub shape: (usize, usize),
}

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| DatabaseError::HomeDirectory)?;
        }
        let database = Self { path };
        database.initialize()?;
        Ok(database)
    }

    pub fn open_default() -> Result<Self, DatabaseError> {
        let base_dirs = BaseDirs::new().ok_or(DatabaseError::HomeDirectory)?;
        Self::open(base_dirs.home_dir().join(".thermoviz").join("thermoviz.db"))
    }

    fn connect(&self) -> Result<Connection, DatabaseError> {
        let connection = Connection::open(&self.path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(connection)
    }

    fn initialize(&self) -> Result<(), DatabaseError> {
        let connection = self.connect()?;
        connection.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                description TEXT,
                file_path TEXT,
                data_json TEXT,
                columns_json TEXT,
                shape_json TEXT
            );
            CREATE TABLE IF NOT EXISTS network_components (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                component_type TEXT NOT NULL,
                properties TEXT,
                created_in_run INTEGER,
                FOREIGN KEY (created_in_run) REFERENCES runs(id) ON DELETE SET NULL
            );
            CREATE TABLE IF NOT EXISTS network_relationships (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                source_component_id INTEGER NOT NULL,
                target_component_id INTEGER NOT NULL,
                relationship_type TEXT NOT NULL,
                properties TEXT,
                created_in_run INTEGER,
                FOREIGN KEY (source_component_id) REFERENCES network_components(id),
                FOREIGN KEY (target_component_id) REFERENCES network_components(id),
                FOREIGN KEY (created_in_run) REFERENCES runs(id) ON DELETE SET NULL,
                CHECK (source_component_id != target_component_id)
            );
            CREATE TABLE IF NOT EXISTS measurements (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                component_id INTEGER,
                run_id INTEGER NOT NULL,
                timestamp REAL,
                measurement_type TEXT NOT NULL,
                value REAL NOT NULL,
                unit TEXT,
                FOREIGN KEY (component_id) REFERENCES network_components(id) ON DELETE SET NULL,
                FOREIGN KEY (run_id) REFERENCES runs(id) ON DELETE CASCADE
            );
            CREATE INDEX IF NOT EXISTS idx_measurements_run_component ON measurements(run_id, component_id);
            CREATE INDEX IF NOT EXISTS idx_measurements_type_time ON measurements(run_id, measurement_type, timestamp);
            CREATE INDEX IF NOT EXISTS idx_components_type ON network_components(component_type);
            CREATE TABLE IF NOT EXISTS app_state (
                id INTEGER PRIMARY KEY,
                key TEXT UNIQUE NOT NULL,
                value TEXT,
                updated_at TEXT NOT NULL
            );
            ",
        )?;

        let has_set_null = connection
            .prepare("PRAGMA foreign_key_list(network_relationships)")?
            .query_map([], |row| {
                Ok((row.get::<_, String>(3)?, row.get::<_, String>(6)?))
            })?
            .filter_map(Result::ok)
            .any(|(column, action)| column == "created_in_run" && action.eq_ignore_ascii_case("SET NULL"));

        let has_relationship_table = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'network_relationships')",
                [],
                |row| row.get::<_, i64>(0),
            )?;
        if has_relationship_table == 1 && !has_set_null {
            connection.execute_batch(
                "
                CREATE TABLE network_relationships_new (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    source_component_id INTEGER NOT NULL,
                    target_component_id INTEGER NOT NULL,
                    relationship_type TEXT NOT NULL,
                    properties TEXT,
                    created_in_run INTEGER,
                    FOREIGN KEY (source_component_id) REFERENCES network_components(id),
                    FOREIGN KEY (target_component_id) REFERENCES network_components(id),
                    FOREIGN KEY (created_in_run) REFERENCES runs(id) ON DELETE SET NULL,
                    CHECK (source_component_id != target_component_id)
                );
                INSERT INTO network_relationships_new
                    (id, source_component_id, target_component_id, relationship_type, properties, created_in_run)
                SELECT id, source_component_id, target_component_id, relationship_type, properties, created_in_run
                FROM network_relationships;
                DROP TABLE network_relationships;
                ALTER TABLE network_relationships_new RENAME TO network_relationships;
                ",
            )?;
        }
        Ok(())
    }

    pub fn add_run(&self, dataset: &Dataset, description: &str, file_path: &str) -> Result<i64, DatabaseError> {
        let timestamp = OffsetDateTime::now_utc().format(&Rfc3339)?;
        let data_json = dataset.to_split_json().to_string();
        let columns_json = serde_json::to_string(dataset.columns())?;
        let shape_json = serde_json::to_string(&[dataset.shape().0, dataset.shape().1])?;
        let connection = self.connect()?;
        connection.execute(
            "INSERT INTO runs (timestamp, description, file_path, data_json, columns_json, shape_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![timestamp, description, file_path, data_json, columns_json, shape_json],
        )?;
        Ok(connection.last_insert_rowid())
    }

    pub fn get_run(&self, id: i64) -> Result<Option<Run>, DatabaseError> {
        let connection = self.connect()?;
        let row = connection
            .query_row(
                "SELECT id, timestamp, description, file_path, data_json FROM runs WHERE id = ?1",
                [id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                    ))
                },
            )
            .optional()?;
        row.map(|(id, timestamp, description, file_path, data_json)| {
            let data_json = data_json.ok_or_else(|| rusqlite::Error::InvalidColumnType(4, "data_json".into(), rusqlite::types::Type::Null))?;
            let dataset = Dataset::from_split_json(&serde_json::from_str::<Value>(&data_json)?)?;
            Ok(Run { id, timestamp, description, file_path, dataset })
        })
        .transpose()
    }

    pub fn list_runs(&self) -> Result<Vec<RunSummary>, DatabaseError> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT id, timestamp, description, file_path, shape_json FROM runs ORDER BY timestamp DESC")?;
        let rows = statement.query_map([], |row| {
            let shape_json: String = row.get(4)?;
            let shape: [usize; 2] = serde_json::from_str(&shape_json).map_err(|error| rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Text, Box::new(error)))?;
            Ok(RunSummary {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                description: row.get(2)?,
                file_path: row.get(3)?,
                shape: (shape[0], shape[1]),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DatabaseError::from)
    }

    pub fn delete_run(&self, id: i64) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        Ok(connection.execute("DELETE FROM runs WHERE id = ?1", [id])? > 0)
    }
}
