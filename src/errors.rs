use ndarray::ShapeError;

use gdal::errors::GdalError;
use png::EncodingError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MapEngineError {
    #[error("TileError: {0}")]
    TileError(String),
    #[error("AffineError: {0}")]
    AffineError(String),
    #[error("Error {0}")]
    Msg(String),
    #[error(transparent)]
    StdError(#[from] std::io::Error),
    #[error(transparent)]
    EncodingError(#[from] EncodingError),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error(transparent)]
    GdalError(#[from] GdalError),
    #[error(transparent)]
    ShapeError(#[from] ShapeError),
}
