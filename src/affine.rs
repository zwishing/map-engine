use crate::errors::MapEngineError;
use serde::{Deserialize, Serialize};
use std::ops::Mul;

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct GeoTransform {
    pub geo: [f64; 6],
}

impl GeoTransform {
    pub fn new(geo: &[f64; 6]) -> Self {
        Self { geo: *geo }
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

    pub fn inv(&self) -> Result<Self, MapEngineError> {
        let (sa, sb, sc, sd, se, sf) = self.to_tuple();

        let determinant = self.determinant();
        if determinant == 0.0 {
            return Err(MapEngineError::AffineError("Determinant is zero".into()));
        }

        let idet = 1.0 / determinant;

        let ra = se * idet;
        let rb = -sb * idet;
        let rd = -sd * idet;
        let re = sa * idet;

        let geo = [ra, rb, -sc * ra - sf * rb, rd, re, -sc * rd - sf * re];
        Ok(Self::new(&geo))
    }

    pub fn determinant(&self) -> f64 {
        let (a, b, _, d, e, _) = self.to_tuple();
        a * e - b * d
    }

    pub fn translation(&self, xoff: f64, yoff: f64) -> Self {
        let geo = [1.0, 0.0, xoff, 0.0, 1.0, yoff];
        Self::new(&geo)
    }

    pub fn xy(&self, row: u32, col: u32) -> (f64, f64) {
        let (coff, roff) = (0.5, 0.5);
        let trans = self.translation(coff, roff);
        let tmp = self * &trans;
        &tmp * (col as f64, row as f64)
    }

    pub fn rowcol(&self, x: f64, y: f64) -> Result<(i32, i32), MapEngineError> {
        let eps = 2.220446049250313e-16;

        let inv = self.inv()?;
        let (fcol, frow) = &inv * (x + eps, y + eps);

        Ok((frow.floor() as i32, fcol.floor() as i32))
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
        Self::new(&geo)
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
        GeoTransform::new(&geo)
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
