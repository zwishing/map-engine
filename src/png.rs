use gdal::raster::GdalType;
use ndarray::{Array, Array2};
use num_traits::Num;
use num_traits::NumCast;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::errors::MapEngineError;
use crate::tiles::TILE_SIZE;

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

pub fn style_tile<N>(arr: Array2<N>, _no_data_value: f64, vmin: f64, vmax: f64) -> Array2<u8>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let arr_f64: Array2<f64> = arr.mapv(|v| v.to_f64().unwrap());
    let normalised = 255.0 * (arr_f64 - vmin) / (vmax - vmin);
    normalised.mapv(|v| v.clamp(0.0, 255.0) as u8)
}

pub fn write_tile<N>(arr: Array2<N>, out_path: &Path, no_data_value: f64, vmin: f64, vmax: f64)
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let styled = style_tile(arr, no_data_value, vmin, vmax);
    write(styled, out_path).unwrap();
}
