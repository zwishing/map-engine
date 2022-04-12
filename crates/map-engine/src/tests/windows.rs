use crate::raster::Raster;
use crate::windows::{intersection, ToWindow, Window};
use std::path::PathBuf;

#[test]
fn test_intersection() {
    let win1 = Window::new(0, 1, 256, 256);
    let win2 = Window::new(200, 201, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, Some(Window::new(200, 201, 56, 56)));
}

#[test]
fn test_no_intersection() {
    let win1 = Window::new(0, 0, 256, 256);
    let win2 = Window::new(256, 256, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, None);
}

#[test]
fn test_scale_window() {
    let win = Window::new(0, 0, 100, 100) * 1.02;
    assert_eq!(win, Window::new(-1, -1, 102, 102));
    assert_eq!(win * (1.0 / 1.02), Window::new(0, 0, 100, 100));
}

#[test]
fn test_bounds() {
    let path = PathBuf::from("src/tests/data/chile_optimised.tif");
    let raster = Raster::new(path).unwrap();
    let (raster_w, raster_h) = raster.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let geo = raster.geo();

    let bounds1 = raster_win.bounds(geo);
    assert_eq!(
        bounds1,
        (
            -8140237.7643,
            -4383204.95,
            -8061966.24733598,
            -4461476.46696402
        )
    );

    let path = PathBuf::from("src/tests/data/chile_32718.tif");
    let raster = Raster::new(path).unwrap();
    let (raster_w, raster_h) = raster.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let geo = raster.geo();

    let bounds2 = raster_win.bounds(geo);
    assert_eq!(
        bounds2,
        (
            666488.1226299047,
            5948097.165587554,
            730510.9325058674,
            5884318.717581347
        )
    );
}

#[test]
fn test_bounds_lat_long() {
    let path = PathBuf::from("src/tests/data/chile_optimised.tif");
    let raster = Raster::new(path).unwrap();
    let (raster_w, raster_h) = raster.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let geo = raster.geo();
    let spatial_ref_code = raster.spatial_ref().ok().unwrap().auth_code().ok().unwrap();

    let bounds1 = raster_win.bounds_lat_long(geo, spatial_ref_code);
    assert_eq!(
        bounds1,
        (
            -36.597889133177326,
            -73.12500000037612,
            -37.1603165468431,
            -72.42187500037613
        )
    );

    let path = PathBuf::from("src/tests/data/chile_32718.tif");
    let raster = Raster::new(path).unwrap();
    let (raster_w, raster_h) = raster.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let geo = raster.geo();
    let spatial_ref_code = raster.spatial_ref().ok().unwrap().auth_code().ok().unwrap();

    let bounds2 = raster_win.bounds_lat_long(geo, spatial_ref_code);
    assert_eq!(
        bounds2,
        (
            -36.59810379341206,
            -73.13869007753485,
            -37.15913425719994,
            -72.40411482800627
        )
    );
}

// #[test]
// fn test_bounds_xy() {
//     let path = PathBuf::from("src/tests/data/chile_optimised.tif");
//     let raster = Raster::new(path).unwrap();
//     let (raster_w, raster_h) = raster.raster_size();
//     let raster_win = Window::new(0, 0, raster_w, raster_h);
//     let geo = raster.geo();
//     let spatial_ref_code = raster.spatial_ref().ok().unwrap().auth_code().ok().unwrap();

//     let bounds1 = raster_win.bounds_xy(geo, spatial_ref_code);
//     assert_eq!(
//         bounds1,
//         (
//             -8140237.7643,
//             -4383204.95,
//             -8061966.24733598,
//             -4461476.466964021
//         )
//     );

//     let path = PathBuf::from("src/tests/data/chile_32718.tif");
//     let raster = Raster::new(path).unwrap();
//     let (raster_w, raster_h) = raster.raster_size();
//     let raster_win = Window::new(0, 0, raster_w, raster_h);
//     let geo = raster.geo();
//     let spatial_ref_code = raster.spatial_ref().ok().unwrap().auth_code().ok().unwrap();

//     let bounds2 = raster_win.bounds_xy(geo, spatial_ref_code);
//     assert_eq!(
//         bounds2,
//         (
//             -8140237.7643,
//             -4383204.95,
//             -8061966.24733598,
//             -4461476.466964021
//         )
//     );
// }
