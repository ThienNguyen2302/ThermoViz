use std::path::{Path, PathBuf};

use directories::BaseDirs;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use thiserror::Error;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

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
    #[error("source and target components must be different")]
    SelfLoop,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub id: i64,
    pub name: String,
    pub component_type: String,
    pub properties: Option<Value>,
    pub created_in_run: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relationship {
    pub id: i64,
    pub source_component_id: i64,
    pub target_component_id: i64,
    pub relationship_type: String,
    pub properties: Option<Value>,
    pub created_in_run: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub id: i64,
    pub component_id: Option<i64>,
    pub run_id: i64,
    pub timestamp: Option<f64>,
    pub measurement_type: String,
    pub value: f64,
    pub unit: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

type ComponentRow = (i64, String, String, Option<String>, Option<i64>);
type RelationshipRow = (i64, i64, i64, String, Option<String>, Option<i64>);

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
            .any(|(column, action)| {
                column == "created_in_run" && action.eq_ignore_ascii_case("SET NULL")
            });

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

    pub fn add_run(
        &self,
        dataset: &Dataset,
        description: &str,
        file_path: &str,
    ) -> Result<i64, DatabaseError> {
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
            let data_json = data_json.ok_or_else(|| {
                rusqlite::Error::InvalidColumnType(
                    4,
                    "data_json".into(),
                    rusqlite::types::Type::Null,
                )
            })?;
            let dataset = Dataset::from_split_json(&serde_json::from_str::<Value>(&data_json)?)?;
            Ok(Run {
                id,
                timestamp,
                description,
                file_path,
                dataset,
            })
        })
        .transpose()
    }

    pub fn list_runs(&self) -> Result<Vec<RunSummary>, DatabaseError> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT id, timestamp, description, file_path, shape_json FROM runs ORDER BY timestamp DESC")?;
        let rows = statement.query_map([], |row| {
            let shape_json: String = row.get(4)?;
            let shape: [usize; 2] = serde_json::from_str(&shape_json).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    4,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;
            Ok(RunSummary {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                description: row.get(2)?,
                file_path: row.get(3)?,
                shape: (shape[0], shape[1]),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn delete_run(&self, id: i64) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        Ok(connection.execute("DELETE FROM runs WHERE id = ?1", [id])? > 0)
    }

    pub fn add_component(
        &self,
        name: &str,
        component_type: &str,
        properties: Option<Value>,
        created_in_run: Option<i64>,
    ) -> Result<i64, DatabaseError> {
        let connection = self.connect()?;
        let properties = properties.map(|value| value.to_string());
        connection.execute("INSERT INTO network_components (name, component_type, properties, created_in_run) VALUES (?1, ?2, ?3, ?4)", params![name, component_type, properties, created_in_run])?;
        Ok(connection.last_insert_rowid())
    }

    fn component_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ComponentRow> {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    }

    fn component_from_tuple(row: ComponentRow) -> Result<Component, DatabaseError> {
        Ok(Component {
            id: row.0,
            name: row.1,
            component_type: row.2,
            properties: row
                .3
                .map(|value| serde_json::from_str(&value))
                .transpose()?,
            created_in_run: row.4,
        })
    }

    pub fn get_component(&self, id: i64) -> Result<Option<Component>, DatabaseError> {
        let connection = self.connect()?;
        let row = connection.query_row("SELECT id, name, component_type, properties, created_in_run FROM network_components WHERE id = ?1", [id], Self::component_from_row).optional()?;
        row.map(Self::component_from_tuple).transpose()
    }

    pub fn get_all_components(&self) -> Result<Vec<Component>, DatabaseError> {
        self.get_components_with_query("SELECT id, name, component_type, properties, created_in_run FROM network_components ORDER BY component_type, name", [])
    }

    pub fn get_components_by_type(
        &self,
        component_type: &str,
    ) -> Result<Vec<Component>, DatabaseError> {
        self.get_components_with_query("SELECT id, name, component_type, properties, created_in_run FROM network_components WHERE component_type = ?1 ORDER BY name", [component_type])
    }

    fn get_components_with_query<P>(
        &self,
        query: &str,
        params: P,
    ) -> Result<Vec<Component>, DatabaseError>
    where
        P: rusqlite::Params,
    {
        let connection = self.connect()?;
        let mut statement = connection.prepare(query)?;
        let rows = statement.query_map(params, Self::component_from_row)?;
        rows.map(|row| {
            row.map_err(DatabaseError::from)
                .and_then(Self::component_from_tuple)
        })
        .collect()
    }

    pub fn update_component(
        &self,
        id: i64,
        name: Option<&str>,
        component_type: Option<&str>,
        properties: Option<Value>,
    ) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        let changed = match (name, component_type, properties) {
            (Some(name), Some(component_type), Some(properties)) => connection.execute("UPDATE network_components SET name = ?1, component_type = ?2, properties = ?3 WHERE id = ?4", params![name, component_type, properties.to_string(), id])?,
            (Some(name), Some(component_type), None) => connection.execute("UPDATE network_components SET name = ?1, component_type = ?2 WHERE id = ?3", params![name, component_type, id])?,
            (Some(name), None, Some(properties)) => connection.execute("UPDATE network_components SET name = ?1, properties = ?2 WHERE id = ?3", params![name, properties.to_string(), id])?,
            (None, Some(component_type), Some(properties)) => connection.execute("UPDATE network_components SET component_type = ?1, properties = ?2 WHERE id = ?3", params![component_type, properties.to_string(), id])?,
            (Some(name), None, None) => connection.execute("UPDATE network_components SET name = ?1 WHERE id = ?2", params![name, id])?,
            (None, Some(component_type), None) => connection.execute("UPDATE network_components SET component_type = ?1 WHERE id = ?2", params![component_type, id])?,
            (None, None, Some(properties)) => connection.execute("UPDATE network_components SET properties = ?1 WHERE id = ?2", params![properties.to_string(), id])?,
            (None, None, None) => 0,
        };
        Ok(changed > 0)
    }

    pub fn delete_component(&self, id: i64) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        connection.execute("DELETE FROM network_relationships WHERE source_component_id = ?1 OR target_component_id = ?1", [id])?;
        Ok(connection.execute("DELETE FROM network_components WHERE id = ?1", [id])? > 0)
    }

    pub fn add_relationship(
        &self,
        source: i64,
        target: i64,
        relationship_type: &str,
        properties: Option<Value>,
        created_in_run: Option<i64>,
    ) -> Result<i64, DatabaseError> {
        if source == target {
            return Err(DatabaseError::SelfLoop);
        }
        let connection = self.connect()?;
        let properties = properties.map(|value| value.to_string());
        connection.execute("INSERT INTO network_relationships (source_component_id, target_component_id, relationship_type, properties, created_in_run) VALUES (?1, ?2, ?3, ?4, ?5)", params![source, target, relationship_type, properties, created_in_run])?;
        Ok(connection.last_insert_rowid())
    }

    fn relationship_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RelationshipRow> {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            row.get(5)?,
        ))
    }

    fn relationship_from_tuple(row: RelationshipRow) -> Result<Relationship, DatabaseError> {
        Ok(Relationship {
            id: row.0,
            source_component_id: row.1,
            target_component_id: row.2,
            relationship_type: row.3,
            properties: row
                .4
                .map(|value| serde_json::from_str(&value))
                .transpose()?,
            created_in_run: row.5,
        })
    }

    pub fn get_relationship(&self, id: i64) -> Result<Option<Relationship>, DatabaseError> {
        let connection = self.connect()?;
        let row = connection.query_row("SELECT id, source_component_id, target_component_id, relationship_type, properties, created_in_run FROM network_relationships WHERE id = ?1", [id], Self::relationship_from_row).optional()?;
        row.map(Self::relationship_from_tuple).transpose()
    }

    pub fn get_relationships_for_component(
        &self,
        component_id: i64,
    ) -> Result<Vec<Relationship>, DatabaseError> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT id, source_component_id, target_component_id, relationship_type, properties, created_in_run FROM network_relationships WHERE source_component_id = ?1 OR target_component_id = ?1 ORDER BY id")?;
        let rows = statement.query_map([component_id], Self::relationship_from_row)?;
        rows.map(|row| {
            row.map_err(DatabaseError::from)
                .and_then(Self::relationship_from_tuple)
        })
        .collect()
    }

    pub fn get_all_relationships(&self) -> Result<Vec<Relationship>, DatabaseError> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT id, source_component_id, target_component_id, relationship_type, properties, created_in_run FROM network_relationships ORDER BY id")?;
        let rows = statement.query_map([], Self::relationship_from_row)?;
        rows.map(|row| {
            row.map_err(DatabaseError::from)
                .and_then(Self::relationship_from_tuple)
        })
        .collect()
    }

    pub fn delete_relationship(&self, id: i64) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        Ok(connection.execute("DELETE FROM network_relationships WHERE id = ?1", [id])? > 0)
    }

    pub fn add_measurement(
        &self,
        component_id: Option<i64>,
        run_id: i64,
        timestamp: Option<f64>,
        measurement_type: &str,
        value: f64,
        unit: Option<&str>,
    ) -> Result<i64, DatabaseError> {
        let connection = self.connect()?;
        connection.execute("INSERT INTO measurements (component_id, run_id, timestamp, measurement_type, value, unit) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![component_id, run_id, timestamp, measurement_type, value, unit])?;
        Ok(connection.last_insert_rowid())
    }

    fn measurement_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Measurement> {
        Ok(Measurement {
            id: row.get(0)?,
            component_id: row.get(1)?,
            run_id: row.get(2)?,
            timestamp: row.get(3)?,
            measurement_type: row.get(4)?,
            value: row.get(5)?,
            unit: row.get(6)?,
        })
    }

    pub fn get_measurements_for_run(
        &self,
        run_id: i64,
        component_id: Option<i64>,
        measurement_type: Option<&str>,
    ) -> Result<Vec<Measurement>, DatabaseError> {
        let connection = self.connect()?;
        let mut query = "SELECT id, component_id, run_id, timestamp, measurement_type, value, unit FROM measurements WHERE run_id = ?1".to_owned();
        if component_id.is_some() {
            query.push_str(" AND component_id = ?2");
        }
        if measurement_type.is_some() {
            query.push_str(if component_id.is_some() {
                " AND measurement_type = ?3"
            } else {
                " AND measurement_type = ?2"
            });
        }
        query.push_str(" ORDER BY timestamp");
        let mut statement = connection.prepare(&query)?;
        let rows = match (component_id, measurement_type) {
            (Some(component), Some(kind)) => {
                statement.query_map(params![run_id, component, kind], Self::measurement_from_row)?
            }
            (Some(component), None) => {
                statement.query_map(params![run_id, component], Self::measurement_from_row)?
            }
            (None, Some(kind)) => {
                statement.query_map(params![run_id, kind], Self::measurement_from_row)?
            }
            (None, None) => statement.query_map([run_id], Self::measurement_from_row)?,
        };
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn get_measurements_for_component(
        &self,
        component_id: i64,
        run_id: Option<i64>,
        measurement_type: Option<&str>,
    ) -> Result<Vec<Measurement>, DatabaseError> {
        let connection = self.connect()?;
        let mut query = "SELECT id, component_id, run_id, timestamp, measurement_type, value, unit FROM measurements WHERE component_id = ?1".to_owned();
        if run_id.is_some() {
            query.push_str(" AND run_id = ?2");
        }
        if measurement_type.is_some() {
            query.push_str(if run_id.is_some() {
                " AND measurement_type = ?3"
            } else {
                " AND measurement_type = ?2"
            });
        }
        query.push_str(" ORDER BY timestamp");
        let mut statement = connection.prepare(&query)?;
        let rows = match (run_id, measurement_type) {
            (Some(run), Some(kind)) => {
                statement.query_map(params![component_id, run, kind], Self::measurement_from_row)?
            }
            (Some(run), None) => {
                statement.query_map(params![component_id, run], Self::measurement_from_row)?
            }
            (None, Some(kind)) => {
                statement.query_map(params![component_id, kind], Self::measurement_from_row)?
            }
            (None, None) => statement.query_map([component_id], Self::measurement_from_row)?,
        };
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn delete_measurement(&self, id: i64) -> Result<bool, DatabaseError> {
        let connection = self.connect()?;
        Ok(connection.execute("DELETE FROM measurements WHERE id = ?1", [id])? > 0)
    }

    pub fn get_neighbors(
        &self,
        component_id: i64,
    ) -> Result<Vec<(i64, String, Option<Value>)>, DatabaseError> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT CASE WHEN source_component_id = ?1 THEN target_component_id ELSE source_component_id END, relationship_type, properties FROM network_relationships WHERE source_component_id = ?1 OR target_component_id = ?1")?;
        let rows = statement.query_map([component_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })?;
        rows.map(|row| {
            let (id, kind, properties) = row?;
            Ok((
                id,
                kind,
                properties
                    .map(|value| serde_json::from_str(&value))
                    .transpose()?,
            ))
        })
        .collect::<Result<Vec<_>, DatabaseError>>()
    }

    pub fn get_component_degree(&self, component_id: i64) -> Result<i64, DatabaseError> {
        let connection = self.connect()?;
        Ok(connection.query_row("SELECT COUNT(*) FROM network_relationships WHERE source_component_id = ?1 OR target_component_id = ?1", [component_id], |row| row.get(0))?)
    }

    pub fn save_app_state(&self, key: &str, value: &Value) -> Result<(), DatabaseError> {
        let timestamp = OffsetDateTime::now_utc().format(&Rfc3339)?;
        let connection = self.connect()?;
        connection.execute("INSERT INTO app_state (id, key, value, updated_at) VALUES ((SELECT id FROM app_state WHERE key = ?1), ?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at", params![key, value.to_string(), timestamp])?;
        Ok(())
    }

    pub fn load_app_state(&self, key: &str) -> Result<Option<Value>, DatabaseError> {
        let connection = self.connect()?;
        let value: Option<String> = connection
            .query_row("SELECT value FROM app_state WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?;
        value
            .map(|value| serde_json::from_str(&value))
            .transpose()
            .map_err(DatabaseError::from)
    }
}
