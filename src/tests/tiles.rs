use gdal::raster::GdalType;
use crate::errors::MapEngineError;
use rulinalg::matrix::{BaseMatrix, Matrix};
use std::path::Path;

use crate::tiles::{read_tile, tile, Tile, xy};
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
async fn test_read_tile_out_of_range<N>() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(76, 156, 8);
    let arr: Result<Matrix<f64>, MapEngineError> = read_tile(&path, &tile, None);
    assert!(arr.is_err());
}
