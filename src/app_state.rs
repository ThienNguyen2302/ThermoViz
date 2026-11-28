use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::{read_excel, Database, DatabaseError, Dataset, ImportError, RunSummary};

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no dataset is loaded")]
    NoDataset,
    #[error("column not found: {0}")]
    MissingColumn(String),
    #[error("column contains a non-numeric value: {0}")]
    NonNumericValue(String),
    #[error("run not found: {0}")]
    RunNotFound(i64),
    #[error("database operation failed: {0}")]
    Database(#[from] DatabaseError),
    #[error("Excel import failed: {0}")]
    Import(#[from] ImportError),
}

#[derive(Debug)]
pub struct AppState {
    database: Database,
    dataset: Option<Dataset>,
    source_path: Option<PathBuf>,
    current_run_id: Option<i64>,
}

impl AppState {
    pub fn new(database: Database) -> Self {
        Self { database, dataset: None, source_path: None, current_run_id: None }
    }

    pub fn load_dataset(&mut self, dataset: Dataset, source_path: Option<&Path>) -> Result<(), AppError> {
        self.dataset = Some(dataset);
        self.source_path = source_path.map(Path::to_path_buf);
        self.current_run_id = None;
        Ok(())
    }

    pub fn load_dataset_selection(&mut self, path: Option<&Path>) -> Result<bool, AppError> {
        let Some(path) = path else { return Ok(false); };
        let dataset = read_excel(path)?;
        self.load_dataset(dataset, Some(path))?;
        Ok(true)
    }

    pub fn dataset(&self) -> Option<&Dataset> {
        self.dataset.as_ref()
    }

    pub fn current_run_id(&self) -> Option<i64> {
        self.current_run_id
    }

    pub fn source_path(&self) -> Option<&Path> {
        self.source_path.as_deref()
    }

    pub fn list_runs(&self) -> Result<Vec<RunSummary>, AppError> {
        Ok(self.database.list_runs()?)
    }

    pub fn plot_points(&self, x_column: &str, y_column: &str) -> Result<Vec<[f64; 2]>, AppError> {
        let dataset = self.dataset.as_ref().ok_or(AppError::NoDataset)?;
        let x_index = dataset.columns().iter().position(|column| column == x_column).ok_or_else(|| AppError::MissingColumn(x_column.to_owned()))?;
        let y_index = dataset.columns().iter().position(|column| column == y_column).ok_or_else(|| AppError::MissingColumn(y_column.to_owned()))?;
        dataset.rows().iter().map(|row| {
            let x = row[x_index].as_f64().filter(|value| value.is_finite()).ok_or_else(|| AppError::NonNumericValue(x_column.to_owned()))?;
            let y = row[y_index].as_f64().filter(|value| value.is_finite()).ok_or_else(|| AppError::NonNumericValue(y_column.to_owned()))?;
            Ok([x, y])
        }).collect()
    }

    pub fn save_current(&mut self, description: Option<&str>) -> Result<Option<i64>, AppError> {
        let Some(description) = description else { return Ok(None); };
        let dataset = self.dataset.as_ref().ok_or(AppError::NoDataset)?;
        let file_path = self.source_path.as_deref().and_then(Path::to_str).unwrap_or("");
        let id = self.database.add_run(dataset, description, file_path)?;
        self.current_run_id = Some(id);
        Ok(Some(id))
    }

    pub fn load_run(&mut self, id: i64) -> Result<(), AppError> {
        let run = self.database.get_run(id)?.ok_or(AppError::RunNotFound(id))?;
        self.dataset = Some(run.dataset);
        self.source_path = run.file_path.filter(|path| !path.is_empty()).map(PathBuf::from);
        self.current_run_id = Some(id);
        Ok(())
    }

    pub fn delete_run(&mut self, id: i64, confirmed: bool) -> Result<Option<bool>, AppError> {
        if !confirmed { return Ok(None); }
        let deleted = self.database.delete_run(id)?;
        if deleted && self.current_run_id == Some(id) {
            self.dataset = None;
            self.source_path = None;
            self.current_run_id = None;
        }
        Ok(Some(deleted))
    }
}
