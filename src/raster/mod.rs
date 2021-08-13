pub mod pixels;

use crate::{
    affine::GeoTransform,
    errors::MapEngineError,
    tiles::{Tile, TILE_SIZE},
    windows::intersection,
    windows::Window,
};
use gdal::{
    raster::{GdalType, RasterBand, ResampleAlg},
    Dataset,
};
use ndarray::{s, Array, Array2, Array3};
use num_traits::{Num, NumCast};
pub use pixels::{driver::MBTILES, RawPixels, StyledPixels};
use std::cmp;
use std::path::PathBuf;

pub struct Raster {
    pub path: PathBuf,
}

impl Raster {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Read a tile from raster file.
    ///
    /// # Arguments
    ///
    /// * `tile` - Tile to read.
    /// * `e_resample_alg` - Resample algorith to use in case interpolations are needed.
    ///
    /// # Examples
    ///
    /// ```
    /// use gdal::raster::ResampleAlg;
    /// use map_engine::{raster::{Raster, RawPixels}, tiles::Tile};
    /// use std::path::PathBuf;
    ///
    /// let path = PathBuf::from("src/tests/data/chile_optimised.tif");
    /// let raster = Raster::new(path);
    /// let tile = Tile::new(304, 624, 10);
    ///
    /// let arr: RawPixels<f64> = raster.read_tile(&tile, Some(&[1]), Some(ResampleAlg::Average)).unwrap();
    /// assert_eq!(arr.as_array().shape(), &[1, 256, 256]);
    /// ```
    pub fn read_tile<P>(
        &self,
        tile: &Tile,
        bands: Option<&[isize]>,
        e_resample_alg: Option<ResampleAlg>,
    ) -> Result<RawPixels<P>, MapEngineError>
    where
        P: GdalType + Copy + Num + NumCast,
        P: ndarray::ScalarOperand,
    {
        let src = Dataset::open(&self.path)?;
        let driver_name = src.driver().short_name();
        // let tile_size = TILE_SIZE as usize;
        let geo = src.geo_transform()?;
        let geo = GeoTransform::new(&geo).to_gdal();
        let win = tile.to_window(&geo)?;

        let all_bands: Vec<_> = (1..=src.raster_count()).collect();
        let mut bands = bands.unwrap_or(&all_bands);
        if driver_name == MBTILES {
            bands = &all_bands;
        }

        let mut container_arr = Array3::<P>::zeros((bands.len(), TILE_SIZE, TILE_SIZE));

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

        // TODO: evaluate if we have to read this every time
        if driver_name == MBTILES {
            container_arr.swap_axes(0, 1);
            container_arr.swap_axes(1, 2);
        }
        Ok(RawPixels::new(container_arr, &driver_name))
    }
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

#[cfg(test)]
mod test {
    use super::*;
    use std::path::Path;

    #[async_std::test]
    async fn test_try_boundless() {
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
