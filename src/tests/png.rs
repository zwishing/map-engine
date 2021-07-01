use gdal::Dataset;
use ndarray::{ArrayBase, Dim, OwnedRepr};
use std::path::Path;

use crate::png::write_tile;
use crate::tiles::{read_tile, Tile};

type My2Df = ArrayBase<OwnedRepr<f64>, Dim<[usize; 2]>>;

#[async_std::test]
async fn test_write() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    let no_data_value = band.no_data_value().unwrap_or(0.0) as u8;
    drop(src);

    let tile = Tile::new(304, 624, 10);
    let arr: My2Df = read_tile(&path, &tile, None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(arr, &out_path, no_data_value);

    let tile = Tile::new(304, 625, 10);
    let arr: My2Df = read_tile(&path, &tile, None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(arr, &out_path, no_data_value);
}
