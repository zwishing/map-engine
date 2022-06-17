//! Types and helpers to work with raster images.
pub mod pixels;

use crate::tiles::get_row_cols;
use crate::{
    affine::GeoTransform,
    errors::MapEngineError,
    tiles::Tile,
    windows::intersection,
    windows::{ToWindow, Window},
};
use gdal::{
    raster::{GdalType, RasterBand, ResampleAlg},
    spatial_ref::SpatialRef,
    Dataset,
};
pub use ndarray::{s, Array, Array2, Array3};
use num_traits::{Num, NumCast};
pub use pixels::{driver::MBTILES, RawPixels, StyledPixels};
use std::cmp;
use std::path::PathBuf;

/// A Raster image.
#[derive(Debug, Clone, PartialEq)]
pub struct Raster {
    path: PathBuf,
    geo: GeoTransform,
    epsg_code: i32,
    driver_name: String,
    raster_count: isize,
    raster_size: (usize, usize),
    no_data_values: Vec<f64>,
}

impl Raster {
    /// Crete a new `Raster`.
    ///
    /// This will open a [`Dataset`] and store some metadata into the `Raster` struct. This serves
    /// as a cache to avoid constantly reading from the file.
    pub fn new(path: PathBuf) -> Result<Self, MapEngineError> {
        let src = Dataset::open(&path)?;
        let geo = src.geo_transform()?;
        let geo = GeoTransform::from_gdal(&geo);
        let no_data_values = (1..=src.raster_count())
            .map(|i| {
                let band = src.rasterband(i).unwrap();
                band.no_data_value().unwrap_or(0.0)
            })
            .collect();
        Ok(Self {
            path,
            geo,
            epsg_code: src.spatial_ref()?.auth_code()?,
            driver_name: src.driver().short_name(),
            raster_count: src.raster_count(),
            raster_size: src.raster_size(),
            no_data_values,
        })
    }

    /// Create a new `Raster` from an open [`Dataset`].
    ///
    /// Usually, you would want to use `Raster::new` but this method is available in case you
    /// already opened a `Dataset`.
    pub fn from_src(path: PathBuf, src: &Dataset) -> Result<Self, MapEngineError> {
        let geo = src.geo_transform()?;
        let geo = GeoTransform::from_gdal(&geo);
        let no_data_values = (1..=src.raster_count())
            .map(|i| {
                let band = src.rasterband(i).unwrap();
                band.no_data_value().unwrap_or(0.0)
            })
            .collect();
        Ok(Self {
            path,
            geo,
            epsg_code: src.spatial_ref()?.auth_code()?,
            driver_name: src.driver().short_name(),
            raster_count: src.raster_count(),
            raster_size: src.raster_size(),
            no_data_values,
        })
    }

    /// Read a tile from raster file.
    ///
    /// # Arguments
    ///
    /// * `tile` - Tile to read.
    /// * `bands` - Bands to read (1-indexed).
    /// * `e_resample_alg` - Resample algorith to use in case interpolations are needed.
    ///
    /// # Examples
    ///
    /// ```
    /// use gdal::raster::ResampleAlg;
    /// use map_engine::{errors::MapEngineError, raster::{Raster, RawPixels}, tiles::Tile};
    /// use std::path::PathBuf;
    ///
    /// fn main() -> Result<(), MapEngineError> {
    ///     let path = PathBuf::from("src/tests/data/chile_optimised.tif");
    ///     let raster = Raster::new(path)?;
    ///     let tile = Tile::new(304, 624, 10);
    ///
    ///     let arr: RawPixels<f64> = raster.read_tile(&tile, Some(&[1]), Some(ResampleAlg::Average), false)?;
    ///     assert_eq!(arr.as_array().shape(), &[1, 256, 256]);
    ///     Ok(())
    /// }
    /// ```
    pub fn read_tile<P>(
        &self,
        tile: &(impl ToWindow + ?Sized),
        bands: Option<&[isize]>,
        e_resample_alg: Option<ResampleAlg>,
        with_mask: bool,
    ) -> Result<RawPixels<P>, MapEngineError>
    where
        P: GdalType + Copy + Num + NumCast,
        P: ndarray::ScalarOperand,
    {
        let src = Dataset::open(&self.path)?;
        let driver_name = self.driver_name();
        let epsg_code = self.epsg_code;
        let win = tile.to_window(self)?;

        let all_bands: Vec<_> = (1..=self.raster_count()).collect();
        let mut bands = bands.unwrap_or(&all_bands);
        if driver_name == MBTILES {
            bands = &all_bands;
        }

        let geo = self.geo();
        let mut container_arr = if epsg_code == 3857 {
            direct_read(&src, tile, &win, bands, e_resample_alg)?
        } else {
            reproject(&src, tile, bands, e_resample_alg, geo)?
        };

        let mask = if with_mask {
            make_mask(self, &win, tile)
        } else {
            None
        };

        // TODO: evaluate if we have to read this every time
        if driver_name == MBTILES {
            container_arr.swap_axes(0, 1);
            container_arr.swap_axes(1, 2);
        }
        Ok(RawPixels::new(container_arr, mask, driver_name))
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn geo(&self) -> &GeoTransform {
        &self.geo
    }

    pub fn spatial_ref(&self) -> Result<SpatialRef, MapEngineError> {
        Ok(SpatialRef::from_epsg(self.epsg_code as u32)?)
    }

    pub fn epsg_code(&self) -> i32 {
        self.epsg_code
    }

    pub fn driver_name(&self) -> &str {
        &self.driver_name
    }

    /// Get number of bands available in the file.
    pub fn raster_count(&self) -> isize {
        self.raster_count
    }

    pub fn raster_size(&self) -> (usize, usize) {
        self.raster_size
    }

    pub fn no_data_values(&self) -> &[f64] {
        &self.no_data_values
    }

    pub fn intersects(&self, tile: &Tile) -> Result<bool, MapEngineError> {
        let (raster_w, raster_h) = self.raster_size();
        let raster_win = Window::new(0, 0, raster_w, raster_h);
        Ok(intersection(&[raster_win, tile.to_window(self)?]).is_some())
    }

    /// Return the bounds of the Raster
    ///
    /// The order of the output is (min_x, max_y, max_x, min_y)
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let geo = self.geo().to_array();
        let (raster_w, raster_h) = self.raster_size();

        let res_x = geo[0];
        let res_y = geo[4];
        let top = geo[2];
        let left = geo[5];
        let bottom = top + res_y * raster_h as f64;
        let right = left + res_x * raster_w as f64;
        (left, top, right, bottom)
    }

    /// Return the vertices of the window
    ///
    /// The order of the vertices is: upper-left, lower-left, lower-right and upper-right
    pub fn vertices(&self) -> [(f64, f64); 4] {
        let (min_x, max_y, max_x, min_y) = self.bounds();
        [
            (min_x, max_y), // Upper-left
            (max_x, max_y), // Upper-right
            (max_x, min_y), // Lower-right
            (min_x, min_y), // Lower-left
        ]
    }

    pub fn to_window(
        &self,
        dst_geo: Option<&GeoTransform>,
        spatial_ref_code: Option<i32>,
    ) -> Result<Window, MapEngineError> {
        if let (Some(dst_geo), Some(spatial_ref_code)) = (dst_geo, spatial_ref_code) {
            let _raster_geo = self.geo();
            let spatial_ref = self.spatial_ref()?;

            let src_ref_code = spatial_ref.auth_code()? as u32;
            let src_spatial_units = spatial_ref
                .linear_units_name()
                .unwrap_or_else(|_| "metre".to_string());
            let src_crs = SpatialRef::from_epsg(src_ref_code)?;

            let dst_crs = gdal::spatial_ref::SpatialRef::from_epsg(spatial_ref_code as u32)?;

            let vertex_trans = gdal::spatial_ref::CoordTransform::new(&dst_crs, &src_crs)?;

            let vertices = self.vertices();
            let mut xs = [vertices[0].0, vertices[1].0, vertices[2].0, vertices[3].0];

            let mut ys = [vertices[0].1, vertices[1].1, vertices[2].1, vertices[3].1];
            let mut zs = [0.0f64; 4];

            // Transform vertices to target CRS
            vertex_trans.transform_coords(&mut ys, &mut xs, &mut zs)?;

            let row_cols = get_row_cols(
                &xs,
                &ys,
                &[(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)],
                dst_geo,
                &src_spatial_units,
            );

            // let is_skewed = (row_cols[0].0 != row_cols[1].0)
            //     || (row_cols[2].0 != row_cols[3].0 || (row_cols[0].1 != row_cols[3].1))
            //     || (row_cols[1].1 != row_cols[2].1);

            Ok(Window::new(
                cmp::min(row_cols[0].1, row_cols[3].1) as isize,
                cmp::min(row_cols[0].0, row_cols[1].0) as isize,
                cmp::max(row_cols[1].1 - row_cols[0].1, row_cols[2].1 - row_cols[3].1) as usize + 1,
                cmp::max(row_cols[3].0 - row_cols[0].0, row_cols[2].0 - row_cols[1].0) as usize + 1,
            ))
        } else {
            let (raster_w, raster_h) = self.raster_size();
            Ok(Window::new(0, 0, raster_w, raster_h))
        }
    }
}

fn direct_read<P>(
    src: &Dataset,
    tile: &(impl ToWindow + ?Sized),
    win: &Window,
    bands: &[isize],
    e_resample_alg: Option<ResampleAlg>,
) -> Result<Array3<P>, MapEngineError>
where
    P: GdalType + Copy + Num + NumCast + ndarray::ScalarOperand,
{
    let mut container_arr =
        Array3::<P>::zeros((bands.len(), tile.out_shape().1, tile.out_shape().0));

    for (out_idx, band_index) in bands.iter().enumerate() {
        let band = src.rasterband(*band_index)?;

        let band_data = try_boundless(src, &band, win, tile.out_shape(), e_resample_alg);
        let band_data = if let Some(d) = band_data {
            d
        } else {
            try_overview(&band, win, tile.out_shape(), e_resample_alg)?
        };

        container_arr
            .slice_mut(s![out_idx, .., ..])
            .assign(&band_data);
    }

    Ok(container_arr)
}

fn reproject<P>(
    src: &Dataset,
    tile: &(impl ToWindow + ?Sized),
    bands: &[isize],
    e_resample_alg: Option<ResampleAlg>,
    src_geo: &GeoTransform,
) -> Result<Array3<P>, MapEngineError>
where
    P: GdalType + Copy + Num + NumCast,
{
    // Create dest Dataset
    let driver = gdal::Driver::get("MEM")?;
    let fname = "/tmp/dst.tif";
    let count = bands.len();
    let out_shape = tile.out_shape();

    let mut dst = driver.create_with_band_type::<P, _>(
        fname,
        out_shape.0 as isize,
        out_shape.1 as isize,
        count as isize,
    )?;
    let win_geo = tile.geotransform(src_geo);

    let dst_geo = win_geo.to_gdal();
    dst.set_geo_transform(&dst_geo.to_array())?;
    dst.set_spatial_ref(&SpatialRef::from_epsg(3857)?)?;

    gdal::raster::reproject(src, &dst)?;

    let mut container_arr = Array3::<P>::zeros((bands.len(), out_shape.1, out_shape.0));

    for (out_idx, band_index) in bands.iter().enumerate() {
        let dst_band = dst.rasterband(*band_index)?;
        let arr = dst_band.read_as_array::<P>((0, 0), out_shape, out_shape, e_resample_alg)?;

        container_arr.slice_mut(s![out_idx, .., ..]).assign(&arr);
    }

    Ok(container_arr)
}

#[allow(clippy::too_many_arguments)]
fn try_overview<N>(
    band: &RasterBand,
    win: &Window,
    out_shape: (usize, usize),
    e_resample_alg: Option<ResampleAlg>,
) -> Result<Array2<N>, MapEngineError>
where
    N: GdalType + Copy + Num,
{
    band.read_as_array::<N>(
        // (new_win.col_off, new_win.row_off),
        // (new_win.width as usize, new_win.height as usize),
        (win.col_off, win.row_off),
        (win.width as usize, win.height as usize),
        out_shape,
        e_resample_alg,
    )
    .map_err(From::from)
}

// Read pixels within a Window
#[allow(clippy::too_many_arguments)]
fn try_boundless<N>(
    src: &Dataset,
    band: &RasterBand,
    win: &Window,
    out_shape: (usize, usize),
    e_resample_alg: Option<ResampleAlg>,
) -> Option<Array2<N>>
where
    N: GdalType + Copy + Num + NumCast,
    N: ndarray::ScalarOperand,
{
    let (raster_w, raster_h) = src.raster_size();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let inter = intersection(&[raster_win, *win]);
    if let Some(inter) = inter {
        if (inter.height >= win.height || inter.width >= win.width)
            && (win.col_off >= 0 && win.row_off >= 0)
            && (win.row_off + win.height as isize) < raster_win.height as isize
            && (win.col_off + win.width as isize) < raster_win.width as isize
        {
            // The image is larger than the tile. Return None to proceed normally (try_overview)
            return None;
        }
    };

    let mut container_arr = match band.no_data_value() {
        None => Array2::<N>::zeros((out_shape.1, out_shape.0)),
        Some(val) => {
            let val = N::from(val)?;
            Array2::<N>::ones((out_shape.1, out_shape.0)) * val
        }
    };

    if inter.is_none() {
        return Some(container_arr);
    };

    let inter = inter.unwrap();
    // The image is smaller than the tile
    let factor = (
        win.width as f64 / inter.width as f64,
        win.height as f64 / inter.height as f64,
    );
    let into_shape = (
        (out_shape.0 as f64 / factor.0).ceil() as usize,
        (out_shape.1 as f64 / factor.1).ceil() as usize,
    );
    let data = band
        .read_as_array::<N>(
            (inter.col_off, inter.row_off),
            (inter.width, inter.height),
            into_shape,
            e_resample_alg,
        )
        .unwrap_or_else(|_| panic!("Cannot read window {:?} from {:?}", inter, src));

    let col_off = if win.col_off < 0 {
        (out_shape.0 as f64 * (win.col_off as f64 / win.width as f64)).trunc() as isize
    } else {
        0
    };
    let row_off = if win.row_off < 0 {
        (out_shape.1 as f64 * (win.row_off as f64 / win.height as f64)).trunc() as isize
    } else {
        0
    };

    let row_range = row_off.abs()
        ..cmp::min(
            row_off.abs() + data.shape()[0] as isize,
            out_shape.1 as isize,
        );
    let col_range = col_off.abs()
        ..cmp::min(
            col_off.abs() + data.shape()[1] as isize,
            out_shape.0 as isize,
        );
    container_arr
        .slice_mut(s![row_range, col_range])
        .assign(&data);
    Some(container_arr)
}

#[allow(clippy::too_many_arguments)]
fn make_mask(
    raster: &Raster,
    win: &Window,
    tile: &(impl ToWindow + ?Sized),
) -> Option<Array3<bool>> {
    let out_shape = tile.out_shape();
    let (raster_w, raster_h) = raster.raster_size();
    let epsg_code = raster.epsg_code();
    let raster_win = Window::new(0, 0, raster_w, raster_h);
    let inter = intersection(&[raster_win, *win]);
    if let Some(inter) = inter {
        if (inter.height >= win.height || inter.width >= win.width)
            && (win.col_off >= 0 && win.row_off >= 0)
            && (win.row_off + win.height as isize) < raster_win.height as isize
            && (win.col_off + win.width as isize) < raster_win.width as isize
        {
            // The image is larger than the tile. Return None to proceed normally (try_overview)
            return None;
        }
    };

    let mut container_arr = Array::from_elem((1, out_shape.1, out_shape.0), false);

    if inter.is_none() {
        return Some(container_arr);
    };

    let inter = inter.unwrap();
    // The image is smaller than the tile
    let factor = (
        win.width as f64 / inter.width as f64,
        win.height as f64 / inter.height as f64,
    );
    let (win_width, win_height) = if epsg_code != 3857 {
        out_shape
    } else {
        (
            (out_shape.0 as f64 / factor.0).ceil() as usize,
            (out_shape.1 as f64 / factor.1).ceil() as usize,
        )
    };

    let col_off = if win.col_off < 0 {
        (out_shape.0 as f64 * (win.col_off as f64 / win.width as f64)).trunc() as isize
    } else {
        0
    };
    let row_off = if win.row_off < 0 {
        (out_shape.1 as f64 * (win.row_off as f64 / win.height as f64)).trunc() as isize
    } else {
        0
    };
    let (row_range, col_range) = if epsg_code != 3857 {
        let row_range = ((out_shape.1 - win_height) as isize)
            ..cmp::min(row_off.abs() + win_height as isize, out_shape.1 as isize);
        let col_range = ((out_shape.0 - win_width) as isize)
            ..cmp::min(col_off.abs() + win_width as isize, out_shape.0 as isize);
        (row_range, col_range)
    } else {
        let row_range =
            row_off.abs()..cmp::min(row_off.abs() + win_height as isize, out_shape.1 as isize);
        let col_range =
            col_off.abs()..cmp::min(col_off.abs() + win_width as isize, out_shape.0 as isize);
        (row_range, col_range)
    };
    container_arr
        .slice_mut(s![.., row_range, col_range])
        .assign(&Array::from_elem((1, win_height, win_width), true));
    Some(container_arr)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::tiles::TILE_SIZE;
    use std::path::Path;

    #[test]
    fn test_try_boundless() {
        let path = Path::new("src/tests/data/chile_optimised.tif");
        let src = Dataset::open(path).unwrap();
        let band = src.rasterband(1).unwrap();
        // The whole image is 1/16 of the window size
        let win = Window::new(0, 0, 2048, 2048); // quad row=0,col=0
        let arr: Array2<f64> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![62..65, 62..65]), expected);
        let win = Window::new(-1024, -512, 2048, 2048); // quad row=1,col=2
        let arr: Array2<f64> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        assert_eq!(arr.slice(s![126..129, 190..193]), expected);
        // Read bottom-right 1/4 of the image
        let win = Window::new(256, 256, 2048, 2048);
        let arr: Array2<f64> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([2251., 2242., 0., 2251., 2259., 0., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![30..33, 30..33]), expected);
        // Read bottom-left 1/4 of the image
        let win = Window::new(-1792, 256, 2048, 2048);
        let arr: Array2<f64> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();
        assert_eq!(arr.shape(), &[256, 256]);
        let expected = Array::from_iter([0., 4645., 4527., 0., 4706., 4297., 0., 0., 0.])
            .into_shape((3, 3))
            .unwrap();
        assert_eq!(arr.slice(s![30..33, 223..226]), expected);

        // These tiles don't exist but they simulate some cases
        let win = Window::new(0, -512, 512, 512 * 2);
        let arr: Option<Array2<f64>> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        );
        assert!(arr.is_some());

        let win = Window::new(0, 256, 512, 512 * 2);
        let arr: Option<Array2<f64>> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        );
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
        let arr: Array2<f32> =
            try_boundless(&src, &band, &win, (TILE_SIZE, TILE_SIZE), None).unwrap();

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

        let arr: Array2<f32> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();

        // Return types should be f32
        let expected = Array::from_iter([
            0.0f32, 4645.0f32, 4527.0f32, 0.0f32, 4706.0f32, 4297.0f32, 0.0f32, 0.0f32, 0.0f32,
        ])
        .into_shape((3, 3))
        .unwrap();
        assert_eq!(arr.slice(s![30..33, 223..226]), expected);

        let arr: Array2<u32> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();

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

        let arr: Array2<u8> = try_boundless(
            &src,
            &band,
            &win,
            (TILE_SIZE, TILE_SIZE),
            Some(ResampleAlg::Average),
        )
        .unwrap();

        // Return types should be u8
        // Using the `as` operator, and because particular u32 values do not fit in u8 they are
        // made whatever the amount of bytes from the smalles type represent.
        let expected = Array::from_iter([0u8, 255, 255, 0, 255, 255, 0, 0, 0])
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

    #[test]
    fn test_intersects() {
        let path = Path::new("src/tests/data/chile_optimised.tif");
        let raster = Raster::new(path.into()).unwrap();
        let tile1 = Tile::new(304, 624, 10);
        assert!(raster.intersects(&tile1).unwrap());
        let tile1 = Tile::new(303, 624, 10);
        assert!(!raster.intersects(&tile1).unwrap());
    }
}
