use crate::affine::GeoTransform;
use crate::errors::MapEngineError;
use crate::mercator::GlobalMercator;
use crate::MAXZOOMLEVEL;
use gdal::raster::{GdalType, RasterBand, ResampleAlg};
use gdal::Dataset;
use ndarray::{s, Array, Array2, Array3};
use num_traits::{Num, NumCast};
use serde::{Deserialize, Serialize};
use std::cmp;
use std::f64::consts::PI;
use std::ops::Div;
use std::path::Path;

const RE: f64 = 6378137.0;
const EPSILON: f64 = 1e-14;
// const LL_EPSILON: f64 = 1e-11;
/// Size of the Tile in pixels
pub const TILE_SIZE: usize = 256;

/// An XYZ web mercator tile
#[derive(Debug, PartialEq)]
pub struct Tile {
    /// Column index
    pub x: u32,
    /// Row index
    pub y: u32,
    /// Zoom level
    pub z: u32,
}

impl Tile {
    pub fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    pub fn to_tuple(&self) -> (u32, u32, u32) {
        (self.x, self.y, self.z)
    }

    /// Return the coordinates (lat, long) of the upper-left tile corner
    pub fn ul(&self) -> (f64, f64) {
        let (xtile, ytile, zoom) = self.to_tuple();
        let z2: f64 = 2u32.pow(zoom).into();
        let lon_deg = (xtile as f64) / z2 * 360.0 - 180.0;
        let lat_rad = (PI * (1.0 - 2.0 * (ytile as f64) / z2)).sinh().atan();
        let lat_deg = lat_rad.to_degrees();
        (lon_deg, lat_deg)
    }

    /// Return a tile from a lower zoom level that contains this tile
    pub fn zoom_out(&self, zoom: Option<u32>) -> Option<Self> {
        if self.z == 0 {
            return None;
        };
        let target_zoom = zoom.unwrap_or(self.z - 1);
        let mut return_tile = Tile::new(self.x, self.y, self.z);
        while return_tile.z > target_zoom {
            let (xtile, ytile, ztile) = (return_tile.x, return_tile.y, return_tile.z);
            let newx = if xtile % 2 == 0 {
                xtile / 2
            } else {
                (xtile - 1) / 2
            };
            let newy = if ytile % 2 == 0 {
                ytile / 2
            } else {
                (ytile - 1) / 2
            };
            let newz = ztile - 1;
            return_tile = Tile::new(newx, newy, newz);
        }
        Some(return_tile)
    }

    /// Return the tiles from a higher zoom level contained by this tile
    pub fn zoom_in(&self, zoom: Option<u32>) -> Option<Vec<Self>> {
        if self.z == MAXZOOMLEVEL {
            return None;
        }
        let target_zoom = zoom.unwrap_or(self.z + 1);
        let mut tiles = vec![Tile::new(self.x, self.y, self.z)];
        while tiles[0].z < target_zoom {
            tiles = tiles
                .iter()
                .map(|tile| {
                    [
                        Tile::new(tile.x * 2, tile.y * 2, tile.z + 1),
                        Tile::new(tile.x * 2 + 1, tile.y * 2, tile.z + 1),
                        Tile::new(tile.x * 2 + 1, tile.y * 2 + 1, tile.z + 1),
                        Tile::new(tile.x * 2, tile.y * 2 + 1, tile.z + 1),
                    ]
                })
                .flatten()
                .collect()
        }
        Some(tiles)
    }
}

fn xy(lng: f64, lat: f64) -> (f64, f64) {
    let x = RE * lng.to_radians();
    let y = if lat <= -90.0 {
        std::f64::NEG_INFINITY
    } else if lat >= 90.0 {
        std::f64::INFINITY
    } else {
        RE * (PI * 0.25 + lat.to_radians() * 0.5).tan().ln()
    };
    (x, y)
}

fn _xy(lng: f64, lat: f64) -> (f64, f64) {
    let x = lng / 360.0 + 0.5;
    let sinlat = lat.to_radians().sin();
    let y = 0.5 - 0.25 * (sinlat + 1.0).ln() / (1.0 - sinlat) / std::f64::consts::PI;
    (x, y)
}

/// Find the `Tile` intersecting the coordinate at a given zoom level
pub fn tile(lng: f64, lat: f64, zoom: u32) -> Tile {
    let (x, y) = _xy(lng, lat);
    let z2 = 2u32.pow(zoom);
    let xtile = if x <= 0.0 {
        0u32
    } else if x >= 1.0 {
        z2 - 1
    } else {
        ((x + EPSILON) * (z2 as f64)).floor() as u32
    };

    let ytile = if y <= 0.0 {
        0u32
    } else if y >= 1.0 {
        z2 - 1
    } else {
        ((y + EPSILON) * (z2 as f64)).floor() as u32
    };

    Tile::new(xtile, ytile, zoom)
}

// fn tiles(west: f64, south: f64, east: f64, north: f64, zoom: u32) -> impl Iterator<Item = Tile> {
//     let bboxes = if west > east {
//         let bbox_west = (-180.0, south, east, north);
//         let bbox_east = (west, south, 180.0, north);
//         vec![bbox_west, bbox_east]
//     } else {
//         vec![(west, south, east, north)]
//     };

//     bboxes
//         .iter()
//         .map(move |(mut w, mut s, mut e, mut n)| {
//             w = f64::max(-180.0, w);
//             s = f64::max(-85.051129, s);
//             e = f64::min(180.0, e);
//             n = f64::min(85.051129, n);
//             let u_tile = tile(w, n, zoom);
//             let lr_tile = tile(e - LL_EPSILON, s + LL_EPSILON, zoom);
//             let range_x = u_tile.x..=lr_tile.x;
//             let range_y = u_tile.y..=lr_tile.y;
//             iproduct!(range_x, range_y).map(move |(i, j)| Tile::new(i, j, zoom.clone()))
//         })
//         .flatten()
// }

/// A data window representing a section of a raster image
#[derive(Debug, Default, PartialEq, Copy, Clone, Serialize, Deserialize)]
pub struct Window {
    col_off: isize,
    row_off: isize,
    width: usize,
    height: usize,
}

impl Window {
    /// Create a new window.
    ///
    /// # Argument
    ///
    /// * `col_off` - Column pixel index of the upper-left corner
    /// * `row_off` - Row pixel index of the upper-left corner
    /// * `width` - Window width in pixels
    /// * `height` - Window height in pixels
    pub fn new(col_off: isize, row_off: isize, width: usize, height: usize) -> Self {
        Window {
            col_off,
            row_off,
            width,
            height,
        }
    }

    /// Get the start and end pixel indices in the row and column space
    pub fn toranges(self) -> ((isize, isize), (isize, isize)) {
        (
            (self.row_off, self.row_off + self.height as isize),
            (self.col_off, self.col_off + self.width as isize),
        )
    }

    /// Check if the window covers 0 pixels
    pub fn is_zero(self) -> bool {
        self.height == 0 || self.width == 0
    }

    // pub fn from_slices(self, rows: (i32, i32), cols: (i32, i32), boudless: bool) -> Self {}
    // pub fn from_bounds(
    //     self,
    //     left: f64,
    //     bottom: f64,
    //     right: f64,
    //     top: f64,
    //     transform: GeoTransform,
    // ) -> Self {
    //     let (row_start, col_start) = transform.rowcol(left, top);
    //     let (row_stop, col_stop) = transform.rowcol(right, bottom);
    //     Self::new(
    //         row_start,
    //         col_start,
    //         col_stop - col_start,
    //         row_stop - row_start,
    //     )
    // }
}

impl Div<f64> for &Window {
    type Output = Window;

    fn div(self, rhs: f64) -> Window {
        Window::new(
            (self.col_off as f64 / rhs).floor() as isize,
            (self.row_off as f64 / rhs).floor() as isize,
            (self.width as f64 / rhs).ceil() as usize,
            (self.height as f64 / rhs).ceil() as usize,
        )
    }
}

// Finds the intersection of 2 windows.
//
// This is a private function used as the inner block of the
// reduce part of `intersection`.
// Users of this API should use `intersection` function directly.
fn intersection2(w0: Window, w1: Window) -> Window {
    if w0.is_zero() || w1.is_zero() {
        return Window::default();
    }

    let v0 = cmp::max(w0.col_off, w1.col_off);
    let v1 = cmp::min(
        w0.col_off + w0.width as isize,
        w1.col_off + w1.width as isize,
    );
    if v0 >= v1 {
        return Window::default();
    }

    let h0 = cmp::max(w0.row_off, w1.row_off);
    let h1 = cmp::min(
        w0.row_off + w0.height as isize,
        w1.row_off + w1.height as isize,
    );
    if h0 >= h1 {
        return Window::default();
    }

    Window {
        col_off: v0,
        row_off: h0,
        width: (v1 - v0) as usize,
        height: (h1 - h0) as usize,
    }
}

/// Find the intersect between multiple [`Window`]s.
///
/// # Arguments
///
/// * `windows` - Windows to intersect.
pub fn intersection(windows: &[Window]) -> Option<Window> {
    let windows = windows.to_vec();

    match windows.into_iter().reduce(intersection2) {
        None => None,
        Some(w) => {
            if w == Window::default() {
                None
            } else {
                Some(w)
            }
        }
    }
}

/// Transform a `Tile` to a `Window`.
///
/// # Arguments
///
/// * `tile` - `Tile` to transform.
/// * `geo` - Raster `GeoTransform` used for the conversion.
pub fn tile2win(tile: &Tile, geo: &GeoTransform) -> Result<Window, MapEngineError> {
    let mercator = GlobalMercator::new(TILE_SIZE);
    let res = geo.geo[0];
    let orig_zoom = mercator.zoom_for_pixel_size(&res);
    let req_overview = 2f64.powf((orig_zoom as f64) - tile.z as f64);
    let (lng, lat) = tile.ul();
    let (x, y) = xy(lng, lat);
    let (row, col) = geo.rowcol(x + res / 2.0, y - res / 2.0)?;
    let tile_size = TILE_SIZE as f64;
    // let row_off: isize = (((row as f64) / tile_size).round() as isize) * (tile_size as isize);
    // let col_off: isize = (((col as f64) / tile_size).round() as isize) * (tile_size as isize);
    let out_size = (tile_size * req_overview).ceil() as usize;
    Ok(Window::new(col as isize, row as isize, out_size, out_size))
}

fn try_overview<N>(
    band: &RasterBand,
    win: &Window,
    // factor: f64,
    e_resample_alg: Option<ResampleAlg>,
) -> Result<Array2<N>, MapEngineError>
where
    N: GdalType + Copy,
{
    // let req_overview = factor.log2().floor() as u32;
    // let (band, new_win) = if req_overview >= 1 {
    //     let overview_in_file = band.overview_count()? as u32;
    //     if req_overview <= overview_in_file {
    //         dbg!(format!("Using overview: {}", req_overview - 1));
    //         let new_win = win / factor;
    //         (band.overview((req_overview - 1) as isize)?, new_win)
    //     } else {
    //         dbg!("Not using overview");
    //         (band, *win)
    //     }
    // } else {
    //     dbg!("Not using overview");
    //     (band, *win)
    // };
    let d = band.read_as::<N>(
        // (new_win.col_off, new_win.row_off),
        // (new_win.width as usize, new_win.height as usize),
        (win.col_off, win.row_off),
        (win.width as usize, win.height as usize),
        (TILE_SIZE, TILE_SIZE),
        e_resample_alg,
    )?;
    Ok(Array::from_iter(d.data).into_shape((TILE_SIZE, TILE_SIZE))?)
}

// Read pixels within a Window
// This is a public function but users should probably use `read_tile` instead.
fn try_boundless<N>(
    src: &Dataset,
    band: &RasterBand,
    win: &Window,
    e_resample_alg: Option<ResampleAlg>,
) -> Option<Array2<N>>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let (raster_w, raster_h) = src.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let mut container_arr = match band.no_data_value() {
        None => Array2::<N>::zeros((TILE_SIZE, TILE_SIZE)),
        Some(val) => {
            let val = N::from(val)?;
            Array2::<N>::ones((TILE_SIZE, TILE_SIZE)) * val
        }
    };

    let inter = intersection(&[raster_win, *win]);
    if inter.is_none() {
        return Some(container_arr);
    };

    let inter = inter.unwrap();
    if (inter.height >= win.height || inter.width >= win.width)
        && (win.col_off >= 0 && win.row_off >= 0)
        && (win.row_off + win.height as isize) < raster_win.height as isize
        && (win.col_off + win.width as isize) < raster_win.width as isize
    {
        // The image is larger than the tile. Return None to proceed normally (try_overview)
        return None;
    }
    // The image is smaller than the tile
    let factor = (
        win.width as f64 / inter.width as f64,
        win.height as f64 / inter.height as f64,
    );
    let into_shape = (
        (TILE_SIZE as f64 / factor.0).floor() as usize,
        (TILE_SIZE as f64 / factor.1).floor() as usize,
    );
    let d = band
        .read_as::<N>(
            (inter.col_off, inter.row_off),
            (inter.width, inter.height),
            into_shape,
            e_resample_alg,
        )
        .unwrap_or_else(|_| panic!("Cannot read window {:?} from {:?}", inter, src));

    let data = Array::from_iter(d.data)
        .into_shape((into_shape.1, into_shape.0))
        .unwrap();
    let col_off = if win.col_off < 0 {
        (TILE_SIZE as f64 * (win.col_off as f64 / win.width as f64)).trunc() as isize
    } else {
        0
    };
    let row_off = if win.row_off < 0 {
        (TILE_SIZE as f64 * (win.row_off as f64 / win.height as f64)).trunc() as isize
    } else {
        0
    };
    let row_range =
        row_off.abs()..cmp::min(row_off.abs() + data.shape()[0] as isize, TILE_SIZE as isize);
    let col_range =
        col_off.abs()..cmp::min(col_off.abs() + data.shape()[1] as isize, TILE_SIZE as isize);
    container_arr
        .slice_mut(s![row_range, col_range])
        .assign(&data);
    Some(container_arr)
}

/// Read a tile from raster file.
///
/// # Arguments
///
/// * `path` - Path to the raster file.
/// * `tile` - Tile to read.
/// * `e_resample_alg` - Resample algorith to use in case interpolations are needed.
///
/// # Examples
///
/// ```
/// use gdal::raster::ResampleAlg;
/// use map_engine::tiles::{read_tile, Tile};
/// use ndarray::Array3;
/// use std::path::Path;
///
/// let path = Path::new("src/tests/data/chile_optimised.tif");
/// assert!(path.exists());
/// let tile = Tile::new(304, 624, 10);
/// let arr: Array3<f64> = read_tile(&path, &tile, Some(&[1]), Some(ResampleAlg::Average)).unwrap();
/// assert_eq!(arr.shape(), &[1, 256, 256]);
/// ```
pub fn read_tile<N>(
    path: &Path,
    tile: &Tile,
    bands: Option<&[isize]>,
    e_resample_alg: Option<ResampleAlg>,
) -> Result<Array3<N>, MapEngineError>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let src = Dataset::open(path)?;
    // let tile_size = TILE_SIZE as usize;
    let geo = src.geo_transform()?;
    let geo = GeoTransform::new(&geo).to_gdal();
    let win = tile2win(tile, &geo)?;

    // dbg!(&tile);
    // dbg!(&res);:w
    //
    // dbg!(&orig_zoom);
    // dbg!(&req_overview);
    // dbg!(&win);

    let all_bands: Vec<_> = (1..=src.raster_count()).collect();
    let bands = bands.unwrap_or(&all_bands);

    let mut container_arr = Array3::<N>::zeros((bands.len(), TILE_SIZE, TILE_SIZE));

    for (out_idx, band_index) in bands.iter().enumerate() {
        let band = src.rasterband(*band_index)?;

        let band_data = try_boundless(&src, &band, &win, e_resample_alg);
        let band_data = if let Some(d) = band_data {
            d
        } else {
            try_overview(
                &band,
                &win,
                // req_overview as f64,
                e_resample_alg,
            )?
        };

        container_arr
            .slice_mut(s![out_idx, .., ..])
            .assign(&band_data);
    }
    Ok(container_arr)
}

#[test]
fn test_intersection2() {
    let w0 = Window::new(0, 0, 10, 10);
    let w1 = Window::new(11, 11, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));

    let w1 = Window::new(11, 11, 10, 10);
    let w0 = Window::new(0, 0, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));

    let w0 = Window::new(0, 0, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 5, 5));

    let w0 = Window::new(5, 5, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 10, 10));

    let w0 = Window::new(5, 5, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 10, 10));

    let w0 = Window::new(0, 0, 0, 0);
    let w1 = Window::new(0, 0, 0, 0);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mercator_xy() {
        let tile = Tile::new(1, 2, 3);
        let (lng, lat) = tile.ul();
        assert_eq!(xy(lng, lat), (-15028131.257091932, 10018754.171394626));
    }

    #[test]
    fn test_try_boundless() {
        let path = Path::new("src/tests/data/chile_optimised.tif");
        let src = Dataset::open(path).unwrap();
        let band = src.rasterband(1).unwrap();
        // The whole image is 1/16 of the window size
        let win = Window::new(0, 0, 2048, 2048); // quad row=0,col=0
        let arr: Array2<f64> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![62..65, 62..65]), expected);
        let win = Window::new(-1024, -512, 2048, 2048); // quad row=1,col=2
        let arr: Array2<f64> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        assert_eq!(arr.slice(s![126..129, 190..193]), expected);
        // Read bottom-right 1/4 of the image
        let win = Window::new(256, 256, 2048, 2048);
        let arr: Array2<f64> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![30..33, 30..33]), expected);
        // Read bottom-left 1/4 of the image
        let win = Window::new(-1792, 256, 2048, 2048);
        let arr: Array2<f64> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([0., 4645., 4527., 0., 4706., 4297., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![30..33, 223..226]), expected);

        // These tiles don't exist but they simulate some cases
        let win = Window::new(0, -512, 512, 512 * 2);
        let arr: Option<Array2<f64>> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average));
        assert!(arr.is_some());

        let win = Window::new(0, 256, 512, 512 * 2);
        let arr: Option<Array2<f64>> = try_boundless(&src, &band, &win, Some(ResampleAlg::Average));
        assert!(arr.is_some());
    }

    #[test]
    fn test_non_intersecting_returns_no_data_tile() {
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

    #[test]
    fn test_generic_function_returns_expected_type() {
        let path = Path::new("src/tests/data/chile_optimised.tif");
        let src = Dataset::open(path).unwrap();
        let band = src.rasterband(1).unwrap();
        let win = Window::new(-1792, 256, 2048, 2048);

        let arr: Array2<f32> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();

        // Return types should be f32
        let expected = Array::from_iter([
            0.0f32, 4645.0f32, 4527.0f32, 0.0f32, 4706.0f32, 4297.0f32, 0.0f32, 0.0f32, 0.0f32,
        ])
        .into_shape((3, 3))
        .unwrap();
        assert_eq!(arr.slice(s![30..33, 223..226]), expected);

        let arr: Array2<u32> =
            try_boundless(&src, &band, &win, Some(ResampleAlg::Average)).unwrap();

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

    #[test]
    fn test_band_type_does_not_fit_in_resulting_type() {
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
}
