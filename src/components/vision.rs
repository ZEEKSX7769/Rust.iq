use std::io::Cursor;

use image::{DynamicImage, ImageFormat, load_from_memory};
use imageproc::contrast::stretch_contrast;

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Decodes an image, applies grayscale contrast stretching, and returns PNG bytes.
pub struct ContrastImageComponent;

impl Component for ContrastImageComponent {
    fn name(&self) -> &'static str {
        "image-contrast"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Vision
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Bytes(bytes) = &request.input else {
            return Err(EngineError::Component {
                component: self.name().into(),
                message: "expected encoded image bytes".into(),
            });
        };
        let image = load_from_memory(bytes).map_err(|error| EngineError::Component {
            component: self.name().into(),
            message: error.to_string(),
        })?;
        let gray = image.to_luma8();
        let (lower, upper) = gray
            .pixels()
            .fold((u8::MAX, u8::MIN), |(low, high), pixel| {
                (low.min(pixel.0[0]), high.max(pixel.0[0]))
            });
        let enhanced = stretch_contrast(&gray, lower, upper, 0, 255);
        let mut output = Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(enhanced)
            .write_to(&mut output, ImageFormat::Png)
            .map_err(|error| EngineError::Component {
                component: self.name().into(),
                message: error.to_string(),
            })?;
        Ok(Value::Bytes(output.into_inner()))
    }
}
