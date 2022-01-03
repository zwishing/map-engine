extern crate lazy_static;

#[cfg(test)]
mod tests;

pub mod affine;
pub mod cmap;
pub mod colour;
pub mod errors;
pub mod gdal;
pub mod mercator;
pub mod png;
pub mod raster;
pub mod style;
pub mod tiles;
pub mod windows;

/// Maximum zoom level supported
pub const MAXZOOMLEVEL: u32 = 32;

/// Available tile formats to request.
///
/// At the moment, only PNG8 tiles are supported.
pub const SUPPORTED_FORMATS: &[&str] = &["png"];
