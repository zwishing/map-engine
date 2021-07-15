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
    /// Gradient
    pub style: Option<String>,
    /// Custom Gradient
    pub style_custom: Option<Vec<(f64, f64, f64, f64)>>,
    /// Minimum pixel value
    pub vmin: Option<f64>,
    /// Maximum pixel value
    pub vmax: Option<f64>,
}
