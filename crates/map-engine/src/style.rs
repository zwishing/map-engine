use crate::cmap::ColourDefinition;
use serde::{Deserialize, Serialize};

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
