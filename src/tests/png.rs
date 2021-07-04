use gdal::Dataset;
use ndarray::Array2;
use std::path::Path;

use crate::png::write_tile;
use crate::tiles::{read_tile, Tile};

#[async_std::test]
async fn test_write() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    let no_data_value = band.no_data_value().unwrap_or(0.0);
    let (vmin, vmax) = (0.0, 27412.0); // We need to read or calculate it from raster

    let tile = Tile::new(304, 624, 10);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(arr, &out_path, no_data_value, vmin, vmax, None).unwrap();

    let tile = Tile::new(304, 625, 10);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(arr, &out_path, no_data_value, vmin, vmax, None).unwrap();
}
