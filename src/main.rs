#[macro_use]
extern crate itertools;
#[macro_use]
extern crate rulinalg;
// use std::path::Path;

#[cfg(test)]
mod tests;

mod affine;
mod errors;
mod mercator;
mod tiles;

fn main() {
    // let path = Path::new("tests/data/chile_oc_0_5cm_100m.tif");
}
