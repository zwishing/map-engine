use anyhow::{anyhow, Result};

use std::ops::Mul;

#[derive(Debug, PartialEq)]
pub struct GeoTransform {
    pub geo: [f64; 6],
}

impl GeoTransform {
    pub fn new(geo: &[f64]) -> Result<Self> {
        if geo.len() == 6 {
            let arr = [geo[0], geo[1], geo[2], geo[3], geo[4], geo[5]];
            Ok(Self { geo: arr })
        } else {
            Err(anyhow!("Geotransform needs 6 values"))
        }
    }

    #[allow(clippy::many_single_char_names)]
    pub fn to_tuple(&self) -> (f64, f64, f64, f64, f64, f64) {
        let a = self.geo[0];
        let b = self.geo[1];
        let c = self.geo[2];
        let d = self.geo[3];
        let e = self.geo[4];
        let f = self.geo[5];
        (a, b, c, d, e, f)
    }

    pub fn inv(&self) -> Self {
        let (sa, sb, sc, sd, se, sf) = self.to_tuple();

        let idet = 1.0 / self.determinant();

        let ra = se * idet;
        let rb = -sb * idet;
        let rd = -sd * idet;
        let re = sa * idet;

        let geo = [ra, rb, -sc * ra - sf * rb, rd, re, -sc * rd - sf * re];

        // We know this is infallible so we just unwrap the result
        Self::new(&geo).unwrap()
    }

    pub fn determinant(&self) -> f64 {
        let (a, b, _, d, e, _) = self.to_tuple();
        a * e - b * d
    }

    pub fn translation(&self, xoff: f64, yoff: f64) -> Self {
        let geo = [1.0, 0.0, xoff, 0.0, 1.0, yoff];

        // Same here, new() is infallible in this case,
        // we are safe to unwrap the result
        Self::new(&geo).unwrap()
    }

    pub fn xy(&self, row: u32, col: u32) -> (f64, f64) {
        let (coff, roff) = (0.5, 0.5);
        let trans = self.translation(coff, roff);
        let tmp = self * &trans;
        &tmp * (col as f64, row as f64)
    }

    pub fn rowcol(&self, x: f64, y: f64) -> (i32, i32) {
        let eps = 0.0;
        let inv = self.inv();
        let (fcol, frow) = &inv * (x + eps, y - eps);

        (frow.floor() as i32, fcol.floor() as i32)
    }

    pub fn to_gdal(&self) -> Self {
        let geo = [
            self.geo[1],
            self.geo[2],
            self.geo[0],
            self.geo[4],
            self.geo[5],
            self.geo[3],
        ];
        Self::new(&geo).unwrap()
    }
}

impl Mul<&GeoTransform> for &GeoTransform {
    type Output = GeoTransform;

    fn mul(self, rhs: &GeoTransform) -> GeoTransform {
        let (sa, sb, sc, sd, se, sf) = self.to_tuple();
        let (oa, ob, oc, od, oe, of) = rhs.to_tuple();
        let geo = [
            sa * oa + sb * od,
            sa * ob + sb * oe,
            sa * oc + sb * of + sc,
            sd * oa + se * od,
            sd * ob + se * oe,
            sd * oc + se * of + sf,
        ];
        GeoTransform::new(&geo).unwrap()
    }
}

// impl<T> From<T> for f64 {
//     fn from(num: T) -> Self {
//         0.0
//     }
// }

// impl<T> Mul<(T, T)> for &GeoTransform {
//     type Output = (f64, f64);

//     fn mul(self, rhs: (T, T)) -> (f64, f64) {
//         let (sa, sb, sc, sd, se, sf) = self.to_tuple();
//         let (vx, vy) = rhs;
//         let vx: f64 = vx.into();
//         let vy: f64 = vy.into();
//         (vx * sa + vy * sb + sc, vx * sd + vy * se + sf)
//     }
// }

impl Mul<(u32, u32)> for &GeoTransform {
    type Output = (f64, f64);

    fn mul(self, rhs: (u32, u32)) -> (f64, f64) {
        let (sa, sb, sc, sd, se, sf) = self.to_tuple();
        let (vx, vy) = rhs;
        let vx: f64 = vx.into();
        let vy: f64 = vy.into();
        (vx * sa + vy * sb + sc, vx * sd + vy * se + sf)
    }
}

impl Mul<(f64, f64)> for &GeoTransform {
    type Output = (f64, f64);

    fn mul(self, rhs: (f64, f64)) -> (f64, f64) {
        let (sa, sb, sc, sd, se, sf) = self.to_tuple();
        let (vx, vy) = rhs;
        let vx: f64 = vx;
        let vy: f64 = vy;
        (vx * sa + vy * sb + sc, vx * sd + vy * se + sf)
    }
}
