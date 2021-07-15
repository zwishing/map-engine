use crate::{
    affine::GeoTransform, errors::MapEngineError, png::empty_png, server::mapsettings::MapSettings,
    tiles::Window,
};
use gdal::Dataset;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// The shared application state.
#[derive(Clone, Debug)]
pub struct State {
    /// Settings for the served maps
    pub maps: HashMap<String, MapSettings>,
    /// Fully-transparent tile served when the requested tile does not intersect the map extent
    pub empty_png: Vec<u8>,
}

impl State {
    /// Create the initial shared state.
    ///
    /// # Arguments
    ///
    /// * `config_path` - Path to the config file.
    pub fn from_file(conf_path: &str) -> Result<Self, MapEngineError> {
        let path = Path::new(conf_path);
        let file = File::open(&path)?;
        let reader = BufReader::new(file);

        let settings: Vec<MapSettings> = serde_json::from_reader(reader)?;

        State::init_state(settings)
    }

    fn init_state(settings: Vec<MapSettings>) -> Result<Self, MapEngineError> {
        let mut maps = HashMap::new();
        for mut map in settings.into_iter() {
            let path = Path::new(&map.path);
            let src = Dataset::open(path)?;
            if map.extent.is_none() {
                let (raster_w, raster_h) = src.raster_size();
                let raster_win = Window::new(0, 0, raster_w, raster_h);
                map.extent = Some(raster_win);
            };

            let geo = src.geo_transform().unwrap();
            let geo = GeoTransform::new(&geo).to_gdal();
            map.geotransform = Some(geo);

            if map.no_data_value.is_none() {
                let band = src.rasterband(1).unwrap();
                let no_data_value = band.no_data_value().unwrap_or(0.0);
                map.no_data_value = Some(vec![no_data_value]);
            }

            maps.insert(map.name.clone(), map);
        }

        let empty_png = empty_png()?;

        Ok(State { maps, empty_png })
    }
}
