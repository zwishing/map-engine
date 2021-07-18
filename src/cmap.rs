// cmaps from python
// Eg: `matplotlib.cm.get_cmap('viridis', 7).colors`
// Potentialy use this data: https://github.com/matplotlib/matplotlib/blob/c06e8709dde6504d396349c0c80ef019c88c3927/lib/matplotlib/_cm_listed.py
use ndarray::Array;
use palette::encoding::Linear;
use palette::encoding::Srgb;
use palette::rgb::Rgb;
use palette::Alpha;
use palette::{Gradient, LinSrgba};

/// A linear RGBA gradient
pub type GradientLinearRGBA = Gradient<Alpha<Rgb<Linear<Srgb>, f64>, f64>>;

const VIRIDIS7: [(f64, f64, f64, f64); 7] = [
    (0.267004, 0.004874, 0.329415, 1.),
    (0.267968, 0.223549, 0.512008, 1.),
    (0.190631, 0.407061, 0.556089, 1.),
    (0.127568, 0.566949, 0.550556, 1.),
    (0.20803, 0.718701, 0.472873, 1.),
    (0.565498, 0.84243, 0.262877, 1.),
    (0.993248, 0.906157, 0.143936, 1.),
];

const INFERNO7: [(f64, f64, f64, f64); 7] = [
    (0.001462, 0.000466, 0.013866, 1.),
    (0.197297, 0.0384, 0.367535, 1.),
    (0.472328, 0.110547, 0.428334, 1.),
    (0.735683, 0.215906, 0.330245, 1.),
    (0.929644, 0.411479, 0.145367, 1.),
    (0.986175, 0.713153, 0.103863, 1.),
    (0.988362, 0.998364, 0.644924, 1.),
];

/// Create a colour gradient.
///
/// The colour space is partitioned equally.
///
/// # Arguments
///
/// * `vmin` - Lower limit (pixel value) of the gradient.
/// * `vmax` - Upper limit (pixel value) of the gradient.
/// * `rgba` - Sequence of rgba tuples.
pub fn make_gradient(vmin: f64, vmax: f64, rgba: &[(f64, f64, f64, f64)]) -> GradientLinearRGBA {
    let nums = Array::linspace(vmin, vmax, rgba.len());
    let cols = nums
        .iter()
        .zip(rgba)
        .map(|(v, comps)| (*v, LinSrgba::from_components(*comps)))
        .collect();
    Gradient::with_domain(cols)
}

#[allow(clippy::type_complexity)]
pub fn make_gradient_with_breaks(nums: &[(f64, (f64, f64, f64, f64))]) -> GradientLinearRGBA {
    let cols = nums
        .iter()
        .map(|(v, comps)| (*v, LinSrgba::from_components(*comps)))
        .collect();
    Gradient::with_domain(cols)
}

/// Create Gradient: ![viridis](https://gitlab.com/spadarian/map_engine/-/raw/master/assets/docs/cmaps/viridis.png)
pub fn viridis(vmin: f64, vmax: f64) -> GradientLinearRGBA {
    make_gradient(vmin, vmax, &VIRIDIS7)
}

/// Create Gradient: ![viridis](https://gitlab.com/spadarian/map_engine/-/raw/master/assets/docs/cmaps/inferno.png)
pub fn inferno(vmin: f64, vmax: f64) -> GradientLinearRGBA {
    make_gradient(vmin, vmax, &INFERNO7)
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_cmap {
        ($test_name:ident, $fn:expr, $colours:expr) => {
            #[test]
            fn $test_name() {
                let len = $colours.len();
                let grad = $fn(0.0, (len - 1) as f64);
                let expected = $colours;
                let from_grad: Vec<(f64, f64, f64, f64)> = (0..len)
                    .into_iter()
                    .map(|i| grad.get(i as f64).into_components())
                    .collect();
                assert_eq!(from_grad, expected)
            }
        };
    }

    test_cmap!(test_viridis, viridis, VIRIDIS7);
    test_cmap!(test_inferno, inferno, INFERNO7);
}
