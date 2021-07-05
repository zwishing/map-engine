use crate::cmap::viridis;
use gdal::raster::GdalType;
use ndarray::{Array, Array2, Array3};
use num_traits::Num;
use num_traits::NumCast;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::cmap::GradientType;
use crate::errors::MapEngineError;
use crate::tiles::TILE_SIZE;

fn write(arr: Array3<u8>, out_path: &Path) -> Result<(), MapEngineError> {
    let file = File::create(out_path)?;
    let w = &mut BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, TILE_SIZE as u32, TILE_SIZE as u32);
    encoder.set_color(png::ColorType::RGBA);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let it = arr.into_iter();
    let data = Array::from_iter(it).to_vec();
    writer.write_image_data(&data[..])?;
    Ok(())
}

/// Apply a colour map to an array.
///
/// # Arguments
///
/// * `arr` - A 2D array to be styled. The values will be casted to `f64`.
/// * `cmap` - A colour map that maps pixel values to rgba. At the moment, only gradients are
/// supported.
/// * `no_data_value` - Pixel value to be set as fully transparent.
pub fn style_tile<N>(arr: Array2<N>, cmap: GradientType, no_data_value: f64) -> Array3<u8>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand + std::fmt::Debug,
{
    let arr_f64: Array2<f64> = arr.mapv(|v| {
        v.to_f64()
            .unwrap_or_else(|| panic!("Cannot cast {:?} to f64", v))
    });

    Array::from_iter(
        arr_f64
            .mapv(|v| {
                let (r, g, b, a) = cmap.get(v).into_components();
                let a = if ((v) - no_data_value).abs() < f64::EPSILON {
                    0u8
                } else {
                    (a * 255.0) as u8
                };
                [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, a]
            })
            .into_iter()
            .flatten(),
    )
    .into_shape((arr.shape()[0], arr.shape()[1], 4))
    .expect("Cannot convert to RGBA")
}

/// Write a styled tile to disk.
///
/// # Arguments
///
/// * `arr` - A 2D array to be styled. The values will be casted to `f64`.
/// * `out_path` - Path were to write the tile.
/// * `no_data_value` - Pixel value to be set as fully transparent.
/// * `vmin` - Lower limit (pixel value) of the gradient.
/// * `vmin` - Upper limit (pixel value) of the gradient.
/// * `cmap` - A colour map that maps pixel values to rgba. At the moment, only gradients are
/// supported.
pub fn write_tile<N>(
    arr: Array2<N>,
    out_path: &Path,
    no_data_value: f64,
    vmin: f64,
    vmax: f64,
    cmap: Option<GradientType>,
) -> Result<(), MapEngineError>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand + std::fmt::Debug,
{
    let styled = style_tile(
        arr,
        cmap.unwrap_or_else(|| viridis(vmin, vmax)),
        no_data_value,
    );
    write(styled, out_path)?;
    Ok(())
}
