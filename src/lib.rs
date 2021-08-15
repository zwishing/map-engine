#[macro_use]
extern crate log;
extern crate lazy_static;

#[cfg(test)]
mod tests;

pub mod affine;
pub mod cmap;
pub mod errors;
pub mod mercator;
pub mod png;
pub mod raster;
pub mod rgba_components;
pub mod server;
pub mod tiles;
pub mod windows;

/// Maximum zoom level supported
pub const MAXZOOMLEVEL: u32 = 32;
