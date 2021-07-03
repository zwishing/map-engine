#[cfg(test)]
mod tests;

mod affine;
mod errors;
mod mercator;
pub mod tiles;

pub const MAXZOOMLEVEL: u32 = 32;
