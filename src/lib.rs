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
pub mod server;
pub mod tiles;

/// Maximum zoom level supported
pub const MAXZOOMLEVEL: u32 = 32;
