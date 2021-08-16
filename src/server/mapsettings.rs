use crate::{affine::GeoTransform, cmap::ColourDefinition, cmap::Composite, windows::Window};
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
    /// Spatial reference system
    pub spatial_ref_code: Option<i32>,
    /// Spatial units
    pub spatial_units: Option<String>,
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
                (0., 0., 0., 1.).into(),
                (1., 1., 1., 1.).into(),
            ])),
            vmin: Some(0.),
            vmax: Some(1.),
            bands: Some(vec![1]),
        }
    }
}

impl MapSettings {
    pub fn get_bands(&self) -> &Vec<isize> {
        self.style
            .as_ref()
            .expect("Style not availble in MapSettings")
            .bands
            .as_ref()
            .expect("Bands not availble in Style")
    }

    pub fn get_no_data_values(&self) -> &Vec<f64> {
        self.no_data_value
            .as_ref()
            .expect("no_data_values not availble in MapSettings")
    }

    pub fn to_composite(&self) -> Composite {
        self.style
            .as_ref()
            .expect("Style not availble in MapSettings")
            .into()
    }
}
