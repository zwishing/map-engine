use gdal::errors::GdalError;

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
