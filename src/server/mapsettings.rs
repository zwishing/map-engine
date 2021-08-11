use crate::{affine::GeoTransform, tiles::Window};
use serde::{Deserialize, Serialize};

/// Configurable setting for individual maps.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapSettings {
    /// Valid extent. If not provided, it defaults to the total image extent.
    pub extent: Option<Window>,
    /// Path to raster file.
    pub path: String,
    /// Name of the map. It is used as part of the URL to request tiles.
    pub name: String,
    // TODO: Make this private
    /// Raster GeoTransform. This is automatically, generated.
    pub geotransform: Option<GeoTransform>,
    /// Pixel value to make transparent.
    pub no_data_value: Option<Vec<f64>>,
    /// Style definition
    pub style: Option<Style>,
    /// GDAL driver used to open the file
    pub driver_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// Name of an available colour map (See: [`crate::cmap`])
    pub name: Option<String>,
    pub colours: Option<ColourDefinition>,
    /// Minimum pixel value
    pub vmin: Option<f64>,
    /// Maximum pixel value
    pub vmax: Option<f64>,
    /// Band index
    pub bands: Option<Vec<isize>>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            name: None,
            colours: Some(ColourDefinition::Colours(vec![
                (0., 0., 0., 1.),
                (1., 1., 1., 1.),
            ])),
            vmin: Some(0.),
            vmax: Some(1.),
            bands: Some(vec![1]),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColourDefinition {
    Colours(Vec<(f64, f64, f64, f64)>),
    ColoursAndBreaks(Vec<(f64, (f64, f64, f64, f64))>),
    RGB([f64; 3], [f64; 3]),
}
