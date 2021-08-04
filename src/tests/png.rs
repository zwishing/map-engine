use crate::cmap::viridis;
use crate::cmap::Composite;
use crate::png::{style_tile, write_tile};
use crate::tiles::{read_tile, Tile};
use gdal::Dataset;
use ndarray::{arr3, s, Array, Array3};
use std::path::Path;

#[async_std::test]
async fn test_write() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    let no_data_value = band.no_data_value().unwrap_or(0.0);
    let (vmin, vmax) = (0.0, 27412.0); // Extracted from raster

    let tile = Tile::new(304, 624, 10);
    let arr: Array3<f64> = read_tile(&path, &tile, Some(&[1]), None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(&arr, &out_path, vec![no_data_value], vmin, vmax, None).unwrap();

    let tile = Tile::new(304, 625, 10);
    let arr: Array3<f64> = read_tile(&path, &tile, Some(&[1]), None).unwrap();
    let out_path = format!("/tmp/tile_{}_{}_{}.png", tile.x, tile.y, tile.z);
    let out_path = Path::new(&out_path);
    write_tile(&arr, &out_path, vec![no_data_value], vmin, vmax, None).unwrap();
}

#[async_std::test]
async fn test_style_tile() {
    let arr = arr3(&[[[0.0, 0.25], [0.5, 1.]], [[0.0, 0.0], [0.0, 0.0]]]);
    let styled = style_tile(
        &arr.clone().slice_move(s![0..1, .., ..]),
        Composite::new_gradient(0.0, 1., &viridis),
        vec![0.25],
    );
    assert_eq!(styled.slice(s![0, 0, ..]).to_vec(), [68, 1, 84, 255]);
    assert_eq!(styled[[0, 1, 3]], 0); // 0.25 is transparent
    let styled = style_tile(
        &arr.clone().slice_move(s![1.., .., ..]),
        Composite::new_gradient(0.0, 1., &viridis),
        vec![0.25],
    );
    assert_eq!(
        Array::from_iter(styled.slice_move(s![.., .., 3]).into_iter()).to_vec(),
        [255, 255, 255, 255]
    ); // No transparent pixels in the second band
}

#[async_std::test]
async fn test_style_rgb_tile() {
    let arr = arr3(&[
        [[1.0, 0.0], [0.0, 0.25]],
        [[0.0, 1.0], [0.0, 0.0]],
        [[0.0, 0.0], [1.0, 0.0]],
    ]);
    let styled = style_tile(
        &arr,
        Composite::new_rgb_composite(vec![0.0, 0.0, 0.0], vec![1.0, 1.0, 1.0]),
        vec![0.25, 0.25, 0.25],
    );
    assert_eq!(styled.slice(s![0, 0, ..]).to_vec(), [255, 0, 0, 255]); // Red pixel
    assert_eq!(styled.slice(s![0, 1, ..]).to_vec(), [0, 255, 0, 255]); // Green pixel
    assert_eq!(styled.slice(s![1, 0, ..]).to_vec(), [0, 0, 255, 255]); // Blue pixel
    assert_eq!(styled.slice(s![1, 1, ..]).to_vec()[3], 0); // Transparent pixel
}

#[async_std::test]
#[should_panic]
async fn test_style_tile_with_gradient_fails() {
    let arr = arr3(&[
        [[1.0, 0.0], [0.0, 0.25]],
        [[0.0, 1.0], [0.0, 0.0]],
        [[0.0, 0.0], [1.0, 0.0]],
    ]);
    // TODO: Should style panic, return a Result, or provide a good default as a fallback?
    style_tile(
        &arr.clone().slice_move(s![1.., .., ..]),
        Composite::new_gradient(0.0, 1., &viridis),
        vec![0.25, 0.25, 0.25], // We should provide 1 value for a Gradient
    );
}

#[async_std::test]
#[should_panic]
async fn test_style_rgb_tile_fails() {
    let arr = arr3(&[
        [[1.0, 0.0], [0.0, 0.25]],
        [[0.0, 1.0], [0.0, 0.0]],
        [[0.0, 0.0], [1.0, 0.0]],
    ]);
    style_tile(
        &arr,
        Composite::new_rgb_composite(vec![0.0, 0.0, 0.0], vec![1.0, 1.0, 1.0]),
        vec![0.25], // We should provide 3 values for a RBG composite
    );
}
