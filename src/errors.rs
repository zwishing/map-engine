use gdal::errors::GdalError;
use png::EncodingError;
use std::io::Error;

#[derive(Debug, Eq, PartialEq)]
pub enum MapEngineError {
    TileError,
    AffineError,
    Msg(String),
}

impl From<GdalError> for MapEngineError {
    fn from(err: GdalError) -> Self {
        MapEngineError::Msg(format!("{}", err))
    }
}

impl From<EncodingError> for MapEngineError {
    fn from(err: EncodingError) -> Self {
        MapEngineError::Msg(format!("{}", err))
    }
}

impl From<Error> for MapEngineError {
    fn from(err: Error) -> Self {
        MapEngineError::Msg(format!("{}", err))
    }
}

impl From<serde_json::Error> for MapEngineError {
    fn from(err: serde_json::Error) -> Self {
        MapEngineError::Msg(format!("{}", err))
    }
}
