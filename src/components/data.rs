use std::io::Cursor;

use polars::prelude::{CsvReadOptions, SerReader};

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Reads CSV input with Polars and returns a normalized schema and row count.
pub struct CsvProfileComponent;

impl Component for CsvProfileComponent {
    fn name(&self) -> &'static str {
        "polars-csv-profile"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Data
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Bytes(csv) = &request.input else {
            return Err(EngineError::Component {
                component: self.name().into(),
                message: "expected CSV bytes".into(),
            });
        };
        let frame = CsvReadOptions::default()
            .with_has_header(true)
            .into_reader_with_file_handle(Cursor::new(csv.clone()))
            .finish()
            .map_err(|error| EngineError::Component {
                component: self.name().into(),
                message: error.to_string(),
            })?;
        let columns: Vec<_> = frame
            .get_column_names()
            .iter()
            .map(ToString::to_string)
            .collect();
        Ok(Value::Json(
            serde_json::json!({ "rows": frame.height(), "columns": columns }),
        ))
    }
}
