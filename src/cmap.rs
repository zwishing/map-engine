use std::num::ParseIntError;

// cmaps from python
// Eg: `matplotlib.cm.get_cmap('viridis', 7).colors`
// Potentialy use this data: https://github.com/matplotlib/matplotlib/blob/c06e8709dde6504d396349c0c80ef019c88c3927/lib/matplotlib/_cm_listed.py
use crate::server::mapsettings::Style;
use ndarray::Array;
use palette::encoding::Linear;
use palette::encoding::Srgb;
use palette::rgb::Rgb;
use palette::Alpha;
use palette::{Gradient, LinSrgba};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::{From, TryInto};

/// A linear RGBA gradient
pub type GradientLinearRGBA = Gradient<Alpha<Rgb<Linear<Srgb>, f64>, f64>>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RgbaComponents {
    AsTuple(f64, f64, f64, f64),
    AsHexString(String),
}

impl RgbaComponents {
    pub fn as_rgba_tuple(&self) -> Result<(f64, f64, f64, f64), ParseIntError> {
        match self {
            RgbaComponents::AsHexString(s) => RgbaComponents::from_str(s)?.as_rgba_tuple(),
            RgbaComponents::AsTuple(r, g, b, a) => Ok((*r, *g, *b, *a)),
        }
    }

    pub fn from_str(s: &str) -> Result<Self, ParseIntError> {
        let mut chars = s.chars();
        chars.next();
        let decoded = RgbaComponents::decode_hex(chars.as_str())?;

        if decoded.len() != 4 {
            panic!("plop");
        }

        Ok(RgbaComponents::AsTuple(
            (decoded[0] as f64) / 255.0,
            (decoded[1] as f64) / 255.0,
            (decoded[2] as f64) / 255.0,
            (decoded[3] as f64) / 255.0,
        ))
    }

    pub fn from_components(r: f64, g: f64, b: f64, a: f64) -> Self {
        RgbaComponents::AsTuple(r, g, b, a)
    }

    pub fn decode_hex(s: &str) -> Result<Vec<u8>, ParseIntError> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
            .collect()
    }
}

const VIRIDIS7: [RgbaComponents; 7] = [
    RgbaComponents::AsTuple(0.267004, 0.004874, 0.329415, 1.),
    RgbaComponents::AsTuple(0.267968, 0.223549, 0.512008, 1.),
    RgbaComponents::AsTuple(0.190631, 0.407061, 0.556089, 1.),
    RgbaComponents::AsTuple(0.127568, 0.566949, 0.550556, 1.),
    RgbaComponents::AsTuple(0.20803, 0.718701, 0.472873, 1.),
    RgbaComponents::AsTuple(0.565498, 0.84243, 0.262877, 1.),
    RgbaComponents::AsTuple(0.993248, 0.906157, 0.143936, 1.),
];

const INFERNO7: [RgbaComponents; 7] = [
    RgbaComponents::AsTuple(0.001462, 0.000466, 0.013866, 1.),
    RgbaComponents::AsTuple(0.197297, 0.0384, 0.367535, 1.),
    RgbaComponents::AsTuple(0.472328, 0.110547, 0.428334, 1.),
    RgbaComponents::AsTuple(0.735683, 0.215906, 0.330245, 1.),
    RgbaComponents::AsTuple(0.929644, 0.411479, 0.145367, 1.),
    RgbaComponents::AsTuple(0.986175, 0.713153, 0.103863, 1.),
    RgbaComponents::AsTuple(0.988362, 0.998364, 0.644924, 1.),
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
fn make_gradient(vmin: f64, vmax: f64, rgba: &[RgbaComponents]) -> GradientLinearRGBA {
    let nums = Array::linspace(vmin, vmax, rgba.len());
    let cols = nums
        .iter()
        .zip(rgba)
        .map(|(v, comps)| {
            let (r, g, b, a) = comps.as_rgba_tuple().unwrap();
            (*v, LinSrgba::new(r, g, b, a))
        })
        .collect();
    Gradient::with_domain(cols)
}

fn make_gradient_with_breaks(nums: &[(f64, RgbaComponents)]) -> GradientLinearRGBA {
    let cols = nums
        .iter()
        .map(|(v, comps)| {
            let (r, g, b, a) = comps.as_rgba_tuple().unwrap();
            (*v, LinSrgba::new(r, g, b, a))
        })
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColourDefinition {
    Discrete(Vec<(isize, RgbaComponents)>),
    Colours(Vec<RgbaComponents>),
    ColoursAndBreaks(Vec<(f64, RgbaComponents)>),
    RGB([f64; 3], [f64; 3]),
}

pub struct Composite {
    vmin: Option<Vec<f64>>,
    vmax: Option<Vec<f64>>,
    #[allow(clippy::type_complexity)]
    cmap_f: Option<Box<dyn Fn(Option<Vec<f64>>, Option<Vec<f64>>) -> GradientLinearRGBA>>,
    hashmap: Option<HashMap<isize, RgbaComponents>>,
    display: Option<String>,
    colour_definition: ColourDefinition,
}

impl Default for Composite {
    fn default() -> Self {
        let closure = move |_: Option<Vec<f64>>, _: Option<Vec<f64>>| viridis(0.0, 1.0);
        Self {
            vmin: Some(vec![0.0]),
            vmax: Some(vec![1.0]),
            cmap_f: Some(Box::new(closure)),
            hashmap: None,
            display: Some("Gradient".to_string()),
            colour_definition: ColourDefinition::Colours(vec![
                RgbaComponents::AsTuple(0.0, 0.0, 0.0, 0.0),
                RgbaComponents::AsTuple(1.0, 1.0, 1.0, 1.0),
            ]),
        }
    }
}

impl std::fmt::Display for Composite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        write!(f, "{}", self.display.as_ref().unwrap_or(&"".to_string()))
    }
}

impl Composite {
    pub fn new_rgb_composite(vmin: Vec<f64>, vmax: Vec<f64>) -> Self {
        Self {
            vmin: Some(vmin.clone()),
            vmax: Some(vmax.clone()),
            display: Some("RGBComposite".to_string()),
            cmap_f: None,
            colour_definition: ColourDefinition::RGB(
                vmin.try_into().unwrap_or_else(|v: Vec<_>| {
                    panic!("Expected a Vec of length {} but it was {}", 4, v.len())
                }),
                vmax.try_into().unwrap_or_else(|v: Vec<_>| {
                    panic!("Expected a Vec of length {} but it was {}", 4, v.len())
                }),
            ),
            ..Default::default()
        }
    }

    pub fn new_gradient(
        vmin: f64,
        vmax: f64,
        cmap_f: &'static dyn Fn(f64, f64) -> GradientLinearRGBA,
    ) -> Self {
        let closure = move |min: Option<Vec<f64>>, max: Option<Vec<f64>>| {
            cmap_f(min.unwrap()[0], max.unwrap()[0])
        };
        Self {
            vmin: Some(vec![vmin]),
            vmax: Some(vec![vmax]),
            cmap_f: Some(Box::new(closure)),
            display: Some("Gradient".to_string()),
            ..Default::default()
        }
    }

    pub fn new_custom_gradient(vmin: f64, vmax: f64, colours: Vec<RgbaComponents>) -> Self {
        let cols = colours.clone();
        let closure = move |min: Option<Vec<f64>>, max: Option<Vec<f64>>| {
            make_gradient(min.unwrap()[0], max.unwrap()[0], &cols)
        };
        Self {
            vmin: Some(vec![vmin]),
            vmax: Some(vec![vmax]),
            cmap_f: Some(Box::new(closure)),
            display: Some("Gradient".to_string()),
            colour_definition: ColourDefinition::Colours(colours),
            ..Default::default()
        }
    }

    pub fn new_gradient_with_breaks(cols_and_breaks: Vec<(f64, RgbaComponents)>) -> Self {
        let cols = cols_and_breaks.clone();
        let closure =
            move |_: Option<Vec<f64>>, _: Option<Vec<f64>>| make_gradient_with_breaks(&cols);
        Self {
            cmap_f: Some(Box::new(closure)),
            display: Some("GradientWithBreaks".to_string()),
            colour_definition: ColourDefinition::ColoursAndBreaks(cols_and_breaks),
            ..Default::default()
        }
    }

    pub fn new_discrete_palette(cols_and_breaks: Vec<(isize, RgbaComponents)>) -> Self {
        let hashmap = cols_and_breaks.clone().into_iter().collect();

        Self {
            display: Some("DiscretePalette".to_string()),
            hashmap: Some(hashmap),
            colour_definition: ColourDefinition::Discrete(cols_and_breaks),
            ..Default::default()
        }
    }
}

fn gradient_handle(comp: &Composite, values: &[f64], no_data_values: Option<&[f64]>) -> [u8; 4] {
    let fun = comp.cmap_f.as_ref().unwrap();
    let col: Alpha<Rgb<Linear<Srgb>, f64>, f64> =
        fun(comp.vmin.clone(), comp.vmax.clone()).get(values[0]);
    let (r, g, b, a) = col.into_components();
    let a = if let Some(ndv) = no_data_values {
        assert!(
            ndv.len() == 1,
            "To use a {} style you need to provide 1 `no_data` value",
            comp
        );
        if (values[0] - ndv[0]).abs() < f64::EPSILON {
            0u8
        } else {
            (a * 255.0) as u8
        }
    } else {
        (a * 255.0) as u8
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, a]
}

fn custom_handle(comp: &Composite, values: &[f64], no_data_values: Option<&[f64]>) -> [u8; 4] {
    let norm: Vec<f64> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            if v > &comp.vmax.as_ref().unwrap()[i] {
                1.0
            } else if v < &comp.vmin.as_ref().unwrap()[i] {
                0.0
            } else {
                (v - comp.vmin.as_ref().unwrap()[i])
                    / (comp.vmax.as_ref().unwrap()[i] - comp.vmin.as_ref().unwrap()[i])
            }
        })
        .collect();
    let (r, g, b, a) = (norm[0], norm[1], norm[2], 1.0);
    let a = if let Some(no_data_values) = no_data_values {
        assert!(
            no_data_values.len() == 3,
            "To use a {} style you need to provide 3 `no_data` values",
            comp
        );
        if no_data_values
            .iter()
            .zip(values)
            .any(|(ndv, v)| (v - ndv).abs() < f64::EPSILON)
        {
            0u8
        } else {
            (a * 255.0) as u8
        }
    } else {
        (a * 255.0) as u8
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, a]
}

fn hashmap_handle(comp: &Composite, values: &[f64]) -> [u8; 4] {
    let val = values[0];
    let hash = comp.hashmap.as_ref().unwrap();
    match hash.get(&(val.trunc() as isize)) {
        Some(t) => match t {
            RgbaComponents::AsTuple(r, g, b, a) => [
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
                (a * 255.0) as u8,
            ],
            // TODO: do actual conversion!
            RgbaComponents::AsHexString(_) => [0, 0, 0, 1],
        },
        None => [0, 0, 0, 0],
    }
}

pub trait HandleGet {
    fn get(&self, values: &[f64], no_data_values: Option<&[f64]>) -> [u8; 4];
}

impl HandleGet for Composite {
    fn get(&self, values: &[f64], no_data_values: std::option::Option<&[f64]>) -> [u8; 4] {
        match &self.colour_definition {
            ColourDefinition::Discrete(_) => hashmap_handle(self, values),
            ColourDefinition::Colours(_) | ColourDefinition::ColoursAndBreaks(_) => {
                gradient_handle(self, values, no_data_values)
            }
            ColourDefinition::RGB(_, _) => custom_handle(self, values, no_data_values),
        }
    }
}

impl From<&Style> for Composite {
    fn from(style: &Style) -> Composite {
        let vmin = style.vmin.expect("vmin not availble in Style");
        let vmax = style.vmax.expect("vmax not availble in Style");
        match style {
            Style {
                name: Some(name), ..
            } => match &name[..] {
                "viridis" => Composite::new_gradient(vmin, vmax, &viridis),
                "inferno" => Composite::new_gradient(vmin, vmax, &inferno),
                _ => Composite::new_gradient(vmin, vmax, &viridis),
            },
            Style {
                colours: Some(col_def),
                ..
            } => match col_def {
                ColourDefinition::Colours(col_vec) => {
                    Composite::new_custom_gradient(vmin, vmax, col_vec.clone())
                }
                ColourDefinition::ColoursAndBreaks(cols_and_breaks) => {
                    Composite::new_gradient_with_breaks(cols_and_breaks.clone())
                }
                ColourDefinition::RGB(vmin, vmax) => {
                    Composite::new_rgb_composite(vmin.to_vec(), vmax.to_vec())
                }
                ColourDefinition::Discrete(col_vec) => {
                    Composite::new_discrete_palette(col_vec.clone())
                }
            },
            _ => Composite::new_gradient(vmin, vmax, &viridis),
        }
    }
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
                let from_grad: Vec<RgbaComponents> = (0..len)
                    .into_iter()
                    .map(|i| {
                        let (r, g, b, a) = grad.get(i as f64).into_components();
                        RgbaComponents::AsTuple(r, g, b, a)
                    })
                    .collect();
                assert_eq!(from_grad, expected)
            }
        };
    }

    test_cmap!(test_viridis, viridis, VIRIDIS7);
    test_cmap!(test_inferno, inferno, INFERNO7);
}
