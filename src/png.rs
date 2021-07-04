use crate::cmap::viridis;
use gdal::raster::GdalType;
use ndarray::{stack, Array, Array2, Array3, Axis};
use num_traits::Num;
use num_traits::NumCast;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::cmap::GradientType;
use crate::errors::MapEngineError;
use crate::tiles::TILE_SIZE;

fn write(arr: Array3<u8>, out_path: &Path) -> Result<(), MapEngineError> {
    let file = File::create(out_path).unwrap();
    let w = &mut BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, TILE_SIZE as u32, TILE_SIZE as u32);
    encoder.set_color(png::ColorType::RGBA);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let it = arr.into_iter();
    let data = Array::from_iter(it).to_vec();
    writer.write_image_data(&data[..]).unwrap();
    Ok(())
}

pub fn style_tile<N>(arr: Array2<N>, no_data_value: f64, cmap: GradientType) -> Array3<u8>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    // let cmap = Gradient::with_domain(vec![
    //     (vmin, LinSrgba::new(1.0, 0.1, 0.1, 1.0)),
    //     (vmax, LinSrgba::new(0.1, 1.0, 1.0, 1.0)),
    // ]);

    let arr_f64: Array2<f64> = arr.mapv(|v| v.to_f64().unwrap());

    // Any good way of doing this in a single map?
    let r = arr_f64.mapv(|v| (cmap.get(v).red * 255.0) as u8);
    let g = arr_f64.mapv(|v| (cmap.get(v).green * 255.0) as u8);
    let b = arr_f64.mapv(|v| (cmap.get(v).blue * 255.0) as u8);
    let a = arr_f64.mapv(|v| {
        if ((v) - no_data_value).abs() < f64::EPSILON {
            0u8
        } else {
            (cmap.get(v).alpha * 255.0) as u8
        }
    });
    stack(Axis(2), &[r.view(), g.view(), b.view(), a.view()]).unwrap()
}

pub fn write_tile<N>(
    arr: Array2<N>,
    out_path: &Path,
    no_data_value: f64,
    vmin: f64,
    vmax: f64,
    cmap: Option<GradientType>,
) where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let styled = style_tile(
        arr,
        no_data_value,
        cmap.unwrap_or_else(|| viridis(vmin, vmax)),
    );
    write(styled, out_path).unwrap();
}
