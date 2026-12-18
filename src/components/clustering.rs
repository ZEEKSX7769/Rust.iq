use linfa::DatasetBase;
use linfa::prelude::{Fit, Predict};
use linfa_clustering::KMeans;
use ndarray::Array2;

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Fits Linfa K-means to a JSON matrix: {"rows":[[...]],"clusters":N}.
pub struct KMeansComponent;

impl Component for KMeansComponent {
    fn name(&self) -> &'static str {
        "linfa-kmeans"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::MachineLearning
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Json(input) = &request.input else {
            return Err(EngineError::Component {
                component: self.name().into(),
                message: "expected JSON rows and clusters".into(),
            });
        };
        let rows = input
            .get("rows")
            .and_then(|v| v.as_array())
            .ok_or_else(|| bad("missing rows matrix"))?;
        let clusters = input
            .get("clusters")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| bad("missing clusters count"))? as usize;
        if rows.is_empty() || clusters == 0 || clusters > rows.len() {
            return Err(bad("clusters must be between 1 and row count"));
        }
        let width = rows[0]
            .as_array()
            .ok_or_else(|| bad("each row must be a numeric array"))?
            .len();
        if width == 0
            || rows
                .iter()
                .any(|r| r.as_array().map(|a| a.len() != width).unwrap_or(true))
        {
            return Err(bad("rows must have equal non-zero width"));
        }
        let values = rows
            .iter()
            .flat_map(|row| {
                row.as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_f64().unwrap_or(f64::NAN))
            })
            .collect::<Vec<_>>();
        if values.iter().any(|x| !x.is_finite()) {
            return Err(bad("rows must contain finite numbers"));
        }
        let matrix =
            Array2::from_shape_vec((rows.len(), width), values).map_err(|e| bad(&e.to_string()))?;
        let dataset = DatasetBase::from(matrix);
        let model = KMeans::params(clusters)
            .fit(&dataset)
            .map_err(|e| bad(&e.to_string()))?;
        let assignments = model.predict(&dataset).to_vec();
        let centroids = model
            .centroids()
            .outer_iter()
            .map(|row| row.to_vec())
            .collect::<Vec<_>>();
        Ok(Value::Json(
            serde_json::json!({"assignments":assignments,"centroids":centroids}),
        ))
    }
}

fn bad(message: &str) -> EngineError {
    EngineError::Component {
        component: "linfa-kmeans".into(),
        message: message.into(),
    }
}
