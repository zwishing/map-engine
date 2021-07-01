use ndarray::{Array, Array2, ArrayBase, Dim, OwnedRepr};
use num_traits::ToPrimitive;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::errors::MapEngineError;
use crate::tiles::TILE_SIZE;

type My2Df = ArrayBase<OwnedRepr<f64>, Dim<[usize; 2]>>;

fn write(arr: Array2<u8>, out_path: &Path) -> Result<(), MapEngineError> {
    let file = File::create(out_path).unwrap();
    let w = &mut BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, TILE_SIZE as u32, TILE_SIZE as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let it = arr.into_iter();
    let data = Array::from_iter(it).to_vec();
    writer.write_image_data(&data[..]).unwrap();
    Ok(())
}

fn my_max(a: f64, b: f64) -> f64 {
    a.max(b)
}

pub fn write_tile(arr: My2Df, out_path: &Path, no_data_value: u8) {
    // Find a better way of finding the max value
    let it = arr.clone().into_iter();
    let max_val = it.reduce(my_max).unwrap();

    let arr2 = arr.mapv(|v| (255.0 * (v / max_val)).to_u8().unwrap_or(no_data_value));

    write(arr2, out_path).unwrap();
}
