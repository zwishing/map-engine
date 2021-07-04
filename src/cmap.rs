use ndarray::Array;
use palette::encoding::Linear;
use palette::encoding::Srgb;
use palette::rgb::Rgb;
use palette::Alpha;
use palette::{Gradient, LinSrgba};

pub type GradientType = Gradient<Alpha<Rgb<Linear<Srgb>, f64>, f64>>;

const VIRIDIS7: [(f64, f64, f64, f64); 7] = [
    (0.267004, 0.004874, 0.329415, 1.),
    (0.267968, 0.223549, 0.512008, 1.),
    (0.190631, 0.407061, 0.556089, 1.),
    (0.127568, 0.566949, 0.550556, 1.),
    (0.20803, 0.718701, 0.472873, 1.),
    (0.565498, 0.84243, 0.262877, 1.),
    (0.993248, 0.906157, 0.143936, 1.),
];

pub fn viridis(vmin: f64, vmax: f64) -> GradientType {
    let nums = Array::linspace(vmin, vmax, VIRIDIS7.len());
    let cols: Vec<(f64, Alpha<_, _>)> = nums
        .iter()
        .zip(&VIRIDIS7)
        .map(|(v, comps)| (*v, LinSrgba::from_components(*comps)))
        .collect();
    Gradient::with_domain(cols)
}
