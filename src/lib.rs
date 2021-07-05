#[cfg(test)]
mod tests;

pub mod affine;
pub mod cmap;
pub mod errors;
pub mod mercator;
pub mod png;
pub mod tiles;

pub const MAXZOOMLEVEL: u32 = 32;
