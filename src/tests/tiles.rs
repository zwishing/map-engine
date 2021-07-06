use gdal::raster::ResampleAlg;
use gdal::Dataset;
use ndarray::{s, Array, Array2};
use std::path::Path;

use crate::tiles::{intersection, read_tile, tile, try_boundless, Tile, Window};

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
async fn test_tile_zoom_out() {
    let tile = Tile::new(0, 0, 2);
    assert_eq!(tile.zoom_out(None).unwrap(), Tile::new(0, 0, 1));
    assert_eq!(tile.zoom_out(Some(0)).unwrap(), Tile::new(0, 0, 0));
    assert_eq!(tile.zoom_out(Some(3)).unwrap(), tile);
    let tile = Tile::new(0, 0, 0);
    assert_eq!(tile.zoom_out(None), None);
}

#[async_std::test]
async fn test_tile_zoom_in() {
    let tile = Tile::new(0, 0, 0);
    assert_eq!(
        tile.zoom_in(None),
        Some(vec![
            Tile::new(0, 0, 1),
            Tile::new(1, 0, 1),
            Tile::new(1, 1, 1),
            Tile::new(0, 1, 1),
        ])
    );
    let children2 = tile.zoom_in(Some(2));
    assert_eq!(children2.as_ref().unwrap().len(), 16);
    assert!(children2.unwrap().iter().all(|t| t.z == 2));
    let tile = Tile::new(0, 0, 32);
    let children_max = tile.zoom_in(None);
    assert_eq!(children_max, None);
}

#[async_std::test]
async fn test_read_tile_float() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    assert!(path.exists());
    let tile = Tile::new(304, 624, 10);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        3671., 3648., 3480., 3696., 3821., 3807., 3599., 3760., 3843.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_int() {
    let path = Path::new("src/tests/data/categorical_optimised.tif");
    assert!(path.exists());
    let tile = Tile::new(304, 624, 10);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([9., 6., 7., 5., 1., 7., 5., 8., 7.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_overview() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(152, 312, 9);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        2307., 2244., 2159., 2304., 2234., 2170., 2312., 2282., 2217.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_overview_no_metadata() {
    let path = Path::new("src/tests/data/chile_no_meta.tif");
    let tile = Tile::new(152, 312, 9);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        2307., 2244., 2159., 2304., 2234., 2170., 2312., 2282., 2217.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_overview_forced_resampling() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(152, 312, 9);
    let arr: Array2<f64> = read_tile(&path, &tile, Some(ResampleAlg::NearestNeighbour)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);

    // Expected if ResampleAlg::Average is being used
    // let expected = Array::from_iter([2307., 2244., 2159.,
    //                                   2304., 2234., 2170.,
    //                                   2312., 2282., 2217.]).into_shape((3, 3)).unwrap();
    // Expected if ResampleAlg::NearestNeighbour is being used
    let expected = Array::from_iter([
        2314., 2184., 2193., 2293., 2208., 2207., 2315., 2269., 2256.,
    ])
    .into_shape((3, 3))
    .unwrap();

    // Note that we can't force a resampling method if we have overviews.
    // GDAL always reads the overview!
    // Is is possible to use a flag to ignore them?
    assert_ne!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_no_overview() {
    let path = Path::new("src/tests/data/chile_no_overview.tif");
    let tile = Tile::new(152, 312, 9);
    let arr: Array2<f64> = read_tile(&path, &tile, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        2307., 2244., 2159., 2304., 2234., 2170., 2312., 2282., 2217.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_no_overview_forced_resampling() {
    let path = Path::new("src/tests/data/chile_no_overview.tif");
    let tile = Tile::new(152, 312, 9);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        2314., 2184., 2193., 2293., 2208., 2207., 2315., 2269., 2256.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_read_tile_with_oversampling() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(608, 1248, 11);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([
        3195., 3674., 3674., 3459., 4019., 4019., 3459., 4019., 4019.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}

#[async_std::test]
async fn test_intersection() {
    let win1 = Window::new(0, 1, 256, 256);
    let win2 = Window::new(200, 201, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, Some(Window::new(200, 201, 56, 56)));
}

#[async_std::test]
async fn test_no_intersection() {
    let win1 = Window::new(0, 0, 256, 256);
    let win2 = Window::new(256, 256, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, None);
}

#[async_std::test]
async fn test_read_tile_completely_out_of_range() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let tile = Tile::new(303, 624, 10);
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::zeros((256, 256));
    assert_eq!(arr, expected);
}

#[async_std::test]
async fn test_try_boundless() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    // The whole image is 1/16 of the window size
    let win = Window::new(0, 0, 2048, 2048); // quad row=0,col=0
    let arr: Array2<f64> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![62..65, 62..65]), expected);
    let win = Window::new(-1024, -512, 2048, 2048); // quad row=1,col=2
    let arr: Array2<f64> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    assert_eq!(arr.slice(s![126..129, 190..193]), expected);
    // Read bottom-right 1/4 of the image
    let win = Window::new(256, 256, 2048, 2048);
    let arr: Array2<f64> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![30..33, 30..33]), expected);
    // Read bottom-left 1/4 of the image
    let win = Window::new(-1792, 256, 2048, 2048);
    let arr: Array2<f64> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([0., 4645., 4527., 0., 4706., 4297., 0., 0., 0.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![30..33, 223..226]), expected);
}

#[async_std::test]
async fn test_read_tile_larger_than_range() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    // The whole image is 1/4 of the window size.
    let tile = Tile::new(76, 156, 8);
    let arr: Array2<f64> = read_tile(&path, &tile, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([2283., 2218., 0., 2312.0, 2226., 0., 0., 0., 0.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![126..129, 126..129]), expected);
    // The whole image is 1/16 of the window size
    let tile = Tile::new(38, 78, 7);
    let arr: Array2<f64> = read_tile(&path, &tile, Some(ResampleAlg::Average)).unwrap();
    assert_eq!(arr.shape(), &[256, 256]);
    let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
        .into_shape((3, 3))
        .unwrap();
    assert_eq!(arr.slice(s![62..65, 62..65]), expected);
}

#[async_std::test]
async fn test_non_intersecting_returns_no_data_tile() {
    let path = Path::new("src/tests/data/categorical_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let mut band = src.rasterband(1).unwrap();

    // A window with no intersecting area, should return an array of no_data_value
    let win = Window::new(2048, 2048, 4096, 4096);

    band.set_no_data_value(2f64).unwrap();
    // Setting the return type to `Array2<f32>` makes the generic algorithm
    // return the expected type.
    let arr: Array2<f32> = try_boundless(&src, &band, &win, None).unwrap();

    // Simulate an array of the same dimensions and values
    let expected: Array2<f32> = Array2::ones((256, 256)) * 2f32;
    assert_eq!(arr, expected);

    // TODO: what's the story here? what do we want to achieve?
    // let _arr2 = arr.mapv(|v| {
    //     v.to_u8()
    //         .unwrap_or(band.no_data_value().unwrap_or(0.0) as u8)
    // });
}

#[async_std::test]
async fn test_generic_function_returns_expected_type() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    let win = Window::new(-1792, 256, 2048, 2048);

    let arr: Array2<f32> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();

    // Return types should be f32
    let expected = Array::from_iter([
        0.0f32, 4645.0f32, 4527.0f32, 0.0f32, 4706.0f32, 4297.0f32, 0.0f32, 0.0f32, 0.0f32,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![30..33, 223..226]), expected);

    let arr: Array2<u32> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();

    // Return types should be u32
    let expected = Array::from_iter([
        0u32, 4645u32, 4527u32, 0u32, 4706u32, 4297u32, 0u32, 0u32, 0u32,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![30..33, 223..226]), expected);

    // Following code does not compile!, type annotations are needed!
    // let arr: Array2<_> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
}

#[async_std::test]
async fn test_band_type_does_not_fit_in_resulting_type() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    let src = Dataset::open(path).unwrap();
    let band = src.rasterband(1).unwrap();
    let win = Window::new(-1792, 256, 2048, 2048);

    let arr: Array2<u8> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();

    // Return types should be u8
    // Using the `as` operator, and because particular u32 values do not fit in u8 they are
    // made whatever the amount of bytes from the smalles type represent.
    let expected = Array::from_iter([0u8, 255u8, 255u8, 0u8, 255u8, 255u8, 0u8, 0u8, 0u8])
        .into_shape((3, 3))
        .unwrap();

    // values not fitting in u8 will be made std::u8::MAX
    assert_eq!(arr.slice(s![30..33, 223..226]), expected);

    // and not "<big-value><big-type> as <small-type>"
    // returns any value, not necessarily <small-type>::MAX
    let not_expected = Array::from_iter([
        0u8,
        4645u32 as u8,
        4527u32 as u8,
        0u8,
        4706u32 as u8,
        4297u32 as u8,
        0u8,
        0u8,
        0u8,
    ])
    .into_shape((3, 3))
    .unwrap();

    assert_ne!(arr.slice(s![30..33, 223..226]), not_expected);
}

#[async_std::test]
async fn test_tile_are_different() {
    let path = Path::new("src/tests/data/chile_optimised.tif");
    assert!(path.exists());
    let tile1 = Tile::new(608, 1248, 11);
    let arr: Array2<f64> = read_tile(&path, &tile1, None).unwrap();
    let expected = Array::from_iter([
        3195., 3674., 3674., 3459., 4019., 4019., 3459., 4019., 4019.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);

    let tile2 = Tile::new(608, 1249, 11);
    let arr: Array2<f64> = read_tile(&path, &tile2, None).unwrap();
    let expected = Array::from_iter([
        5129., 5151., 5151., 5143., 5171., 5171., 5143., 5171., 5171.,
    ])
    .into_shape((3, 3))
    .unwrap();
    assert_eq!(arr.slice(s![253..256, 253..256]), expected);
}
