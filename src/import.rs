use std::path::Path;

use calamine::{open_workbook_auto, Data, Reader};
use serde_json::Value;
use thiserror::Error;

use crate::{Dataset, DatasetError};

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("failed to open workbook: {0}")]
    Workbook(#[from] calamine::Error),
    #[error("workbook has no worksheets")]
    NoSheet,
    #[error("worksheet has no header row")]
    NoHeader,
    #[error("worksheet contains invalid tabular data: {0}")]
    Dataset(#[from] DatasetError),
}

pub fn read_excel(path: impl AsRef<Path>) -> Result<Dataset, ImportError> {
    let mut workbook = open_workbook_auto(path)?;
    let range = workbook.worksheet_range_at(0).ok_or(ImportError::NoSheet)??;
    let mut rows = range.rows();
    let header = rows.next().ok_or(ImportError::NoHeader)?;
    let columns = header.iter().map(cell_to_string).collect::<Vec<_>>();
    let values = rows
        .map(|row| row.iter().map(cell_to_value).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    Ok(Dataset::new(columns, values)?)
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(value) => value.clone(),
        Data::Float(value) => value.to_string(),
        Data::Int(value) => value.to_string(),
        Data::Bool(value) => value.to_string(),
        Data::DateTime(value) => value.to_string(),
        Data::DateTimeIso(value) => value.clone(),
        Data::DurationIso(value) => value.clone(),
        Data::Error(value) => value.to_string(),
    }
}

fn cell_to_value(cell: &Data) -> Value {
    match cell {
        Data::Empty => Value::Null,
        Data::String(value) => Value::String(value.clone()),
        Data::Float(value) => serde_json::json!(value),
        Data::Int(value) => serde_json::json!(value),
        Data::Bool(value) => serde_json::json!(value),
        Data::DateTime(value) => serde_json::json!(value.to_string()),
        Data::DateTimeIso(value) => Value::String(value.clone()),
        Data::DurationIso(value) => Value::String(value.clone()),
        Data::Error(value) => Value::String(value.to_string()),
    }
}
