use gdal::raster::{GdalType, ResampleAlg};
use crate::errors::MapEngineError;
use rulinalg::matrix::{BaseMatrix, Matrix};
use std::path::Path;

use crate::tiles::{read_tile, tile, Tile, xy, Window, intersection};
use crate::affine::GeoTransform;

// #[async_std::test]
// async fn read_window_from_raster_file() {
//     let path = Path::new("src/tests/data/chile_oc_0_5cm_100m.tif");
//     assert_eq!(path.exists(), true);
//     let arr = read_window(path).unwrap();
//     let band = arr.rasterband(1).unwrap();
//     let geo = arr.geo_transform().unwrap();
//     let geo_transform = GeoTransform::new(&geo);
//     // let d = band.read_as::<f32>((0, 0), (5, 5), (5, 5)).unwrap();
//     // print!("{:?}", geo);
// }

#[async_std::test]
async fn test_tile() {
    assert_eq!(tile(0.0, 0.0, 0), Tile::new(0, 0, 0));
    assert_eq!(tile(0.0, 0.0, 10), Tile::new(512, 512, 10));
}

#[async_std::test]
async fn test_tile_ul() {
    let tile = Tile::new(1, 2, 3);
    assert_eq!(tile.ul(), (-135.0, 66.51326044311186));
}

#[async_std::test]
async fn test_mercator_xy() {
    let tile = Tile::new(1, 2, 3);
    let (lng, lat) = tile.ul();
    assert_eq!(xy(lng, lat), (-15028131.257091932, 10018754.171394626));
}

#[async_std::test]
async fn test_read_tile_float() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    assert_eq!(path.exists(), true);
    let tile = Tile::new(304, 624, 10);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [3671., 3648., 3480.,
                                      3696., 3821., 3807.,
                                      3599., 3760., 3843.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_int() {
    let path = Path::new("src/tests/data/categorical_optimised.tif");
    assert_eq!(path.exists(), true);
    let tile = Tile::new(304, 624, 10);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [9, 6, 7, 5, 1, 7, 5, 8, 7]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_overview() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(152, 312, 9);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [2307., 2244., 2159.,
                                      2304., 2234., 2170.,
                                      2312., 2282., 2217.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_overview_no_metadata() {
    let path = Path::new("src/tests/data/chile_no_meta.tif");
    let tile = Tile::new(152, 312, 9);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [2307., 2244., 2159.,
                                      2304., 2234., 2170.,
                                      2312., 2282., 2217.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_overview_forced_resampling() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(152, 312, 9);
    let arr = read_tile(&path, &tile, Some(ResampleAlg::NearestNeighbour)).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));

    // Expected if ResampleAlg::Average is being used
    // let expected = Matrix::new(3, 3, [2307., 2244., 2159.,
    //                                   2304., 2234., 2170.,
    //                                   2312., 2282., 2217.]);
    // Expected if ResampleAlg::NearestNeighbour is being used
    let expected = Matrix::new(3, 3, [2314., 2184., 2193.,
                                      2293., 2208., 2207.,
                                      2315., 2269., 2256.]);
    let slice = (253..256).collect::<Vec<_>>();

    // Note that we can't force a resampling method if we have overviews.
    // GDAL always reads the overview!
    // Is is possible to use a flag to ignore them?
    assert_ne!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_no_overview() {
    let path = Path::new("src/tests/data/chile_no_overview.tif");
    let tile = Tile::new(152, 312, 9);
    let arr = read_tile(&path, &tile, Some(ResampleAlg::Average)).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [2307., 2244., 2159.,
                                      2304., 2234., 2170.,
                                      2312., 2282., 2217.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_no_overview_forced_resampling() {
    let path = Path::new("src/tests/data/chile_no_overview.tif");
    let tile = Tile::new(152, 312, 9);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [2314., 2184., 2193.,
                                      2293., 2208., 2207.,
                                      2315., 2269., 2256.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_read_tile_with_oversampling() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(608, 1248, 11);
    let arr = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::new(3, 3, [3195., 3674., 3674.,
                                      3459., 4019., 4019.,
                                      3459., 4019., 4019.]);
    let slice = (253..256).collect::<Vec<_>>();
    assert_eq!(arr.select(&slice, &slice), expected);
}

#[async_std::test]
async fn test_intersection() {
    let win1 = Window::new(0, 1, 256, 256);
    let win2 = Window::new(200, 201, 256, 256);
    let inter = intersection(vec![win1, win2]);
    assert_eq!(inter, Some(Window::new(200, 201, 56, 56)))
}

#[async_std::test]
async fn test_no_intersection() {
    let win1 = Window::new(0, 0, 256, 256);
    let win2 = Window::new(256, 256, 256, 256);
    let inter = intersection(vec![win1, win2]);
    assert_eq!(inter, None)
}

#[async_std::test]
async fn test_read_tile_completely_out_of_range() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(303, 624, 10);
    let arr: Matrix<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!((arr.rows(), arr.cols()), (256, 256));
    let expected = Matrix::<f64>::zeros(256, 256);
    assert_eq!(arr, expected);
}
