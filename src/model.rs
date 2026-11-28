use serde_json::{json, Value};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DatasetError {
    #[error("dataset row {row} has {actual} cells; expected {expected}")]
    RowWidth {
        row: usize,
        actual: usize,
        expected: usize,
    },
    #[error("split dataset must contain a string array named columns")]
    MissingColumns,
    #[error("split dataset must contain an array named data")]
    MissingData,
    #[error("split dataset data must be an array of arrays")]
    InvalidData,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dataset {
    columns: Vec<String>,
    rows: Vec<Vec<Value>>,
}

impl Dataset {
    pub fn new(columns: Vec<String>, rows: Vec<Vec<Value>>) -> Result<Self, DatasetError> {
        let expected = columns.len();
        for (row, values) in rows.iter().enumerate() {
            if values.len() != expected {
                return Err(DatasetError::RowWidth {
                    row,
                    actual: values.len(),
                    expected,
                });
            }
        }
        Ok(Self { columns, rows })
    }

    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    pub fn rows(&self) -> &[Vec<Value>] {
        &self.rows
    }

    pub fn shape(&self) -> (usize, usize) {
        (self.rows.len(), self.columns.len())
    }

    pub fn to_split_json(&self) -> Value {
        let index: Vec<usize> = (0..self.rows.len()).collect();
        json!({
            "columns": self.columns,
            "index": index,
            "data": self.rows,
        })
    }

    pub fn from_split_json(value: &Value) -> Result<Self, DatasetError> {
        let columns = value
            .get("columns")
            .and_then(Value::as_array)
            .ok_or(DatasetError::MissingColumns)?
            .iter()
            .map(|column| column.as_str().map(str::to_owned).ok_or(DatasetError::MissingColumns))
            .collect::<Result<Vec<_>, _>>()?;
        let rows = value
            .get("data")
            .and_then(Value::as_array)
            .ok_or(DatasetError::MissingData)?
            .iter()
            .map(|row| row.as_array().cloned().ok_or(DatasetError::InvalidData))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(columns, rows)
    }
}
