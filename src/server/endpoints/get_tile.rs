use crate::{
    cmap::{self, Composite},
    png::{style_tile, write_rgba8, EMPTY_PNG},
    server::{
        mapsettings::{ColourDefinition, MapSettings, Style},
        state::State,
        SUPPORTED_FORMATS,
    },
    tiles::{intersection, read_tile, tile2win, Tile, TILE_SIZE},
};
use ndarray::{Array, Array3};
use std::io::{BufWriter, Write};
use std::path::Path;
use tide::{http::mime, Request, Response, StatusCode};

/// Generate a tile given a XYZ URL.
pub async fn get_tile(req: Request<State>) -> tide::Result<impl Into<Response>> {
    let map_name = req.param("map_name")?;
    let z: u32 = req.param("z")?.parse()?;
    let x: u32 = req.param("x")?.parse()?;
    let mut y_ext = req.param("y")?.split('.');
    let y: u32 = y_ext.next().unwrap().parse()?;
    let ext = y_ext.next().unwrap_or("png");

    if !SUPPORTED_FORMATS.contains(&ext) {
        return Ok(Response::builder(StatusCode::NotImplemented)
            .body(format!("The extension {:?} is not yet supported", ext)));
    }

    if !&req.state().maps.contains_key(map_name) {
        return Ok(Response::builder(StatusCode::NotFound)
            .body(format!("The map {:?} does not exist", map_name)));
    }
    let req_map = req.state().maps.get(map_name).unwrap();

    let tile = Tile::new(x, y, z);

    let win = tile2win(&tile, req_map.geotransform.as_ref().unwrap()).expect("Invalid tile");
    if intersection(&[win, req_map.extent.unwrap()]).is_none() {
        info!(
            "{:?} does not intersect {}. Returning empty {}",
            tile, map_name, ext
        );
        return Ok(Response::builder(StatusCode::Ok)
            .content_type(mime::PNG)
            .body(EMPTY_PNG.clone()));
    }

    info!("Processing {:?} ({:?}) for {:?}", tile, ext, map_name);

    let style_gradient = make_gradient_from_map_settings(req_map);
    let bands = req_map
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .bands
        .as_ref()
        .expect("Bands not availble in Style");

    let no_data_value = req_map
        .no_data_value
        .as_ref()
        .expect("no_data_values not availble in MapSettings");
    let style_no_data_value = bands
        .iter()
        .map(|v| no_data_value[*v as usize - 1])
        .collect();

    let path = Path::new(&req_map.path);

    let styled = if let Some(driver_name) = req_map.driver_name.as_ref() {
        #[allow(clippy::single_match)]
        match driver_name.as_ref() {
            "MBTiles" => {
                let mut arr: Array3<u8> = read_tile(path, &tile, None, None).unwrap();
                arr.swap_axes(0, 1);
                arr.swap_axes(1, 2);
                arr
            }
            _ => {
                // TODO: Deal with error
                let arr: Array3<f64> = read_tile(path, &tile, Some(bands), None).unwrap();
                // TODO: Move no_data_values to style?
                style_tile(&arr, style_gradient, style_no_data_value)
            }
        }
    } else {
        error!("Map {} has an unknown driver", req_map.path);
        Array::<u8, _>::zeros((4, TILE_SIZE, TILE_SIZE))
    };

    let mut buffer = Vec::<u8>::new();
    let mut w: BufWriter<&mut Vec<u8>> = BufWriter::new(buffer.as_mut());
    write_rgba8(styled, &mut w).unwrap();
    w.flush().unwrap();
    drop(w);

    let response = Response::builder(StatusCode::Ok)
        .content_type(mime::PNG)
        .body(buffer);
    Ok(response)
}

fn make_gradient_from_map_settings(req_map: &MapSettings) -> Composite {
    let style = req_map
        .style
        .as_ref()
        .expect("Style not availble in MapSettings");
    let vmin = style.vmin.expect("vmin not availble in Style");
    let vmax = style.vmax.expect("vmax not availble in Style");

    match style {
        Style {
            name: Some(name), ..
        } => match &name[..] {
            "viridis" => Composite::new_gradient(vmin, vmax, &cmap::viridis),
            "inferno" => Composite::new_gradient(vmin, vmax, &cmap::inferno),
            _ => Composite::new_gradient(vmin, vmax, &cmap::viridis),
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
        },
        _ => Composite::new_gradient(vmin, vmax, &cmap::viridis),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_inferno() {
        let style = Style {
            name: Some("inferno".to_string()),
            vmin: Some(0.0),
            vmax: Some(100.0),
            colours: None,
            bands: None,
        };
        let settings = MapSettings {
            style: Some(style),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);

        assert_eq!([0, 0, 3, 255], gradient.get(&[0.0], None));
        assert_eq!([252, 254, 164, 255], gradient.get(&[100.0], None));

        assert_eq!(gradient.get(&[0.0], None), [0, 0, 3, 255]);
        assert_eq!(gradient.get(&[100.0], None), [252, 254, 164, 255]);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_viridis() {
        let style = Style {
            name: Some("viridis".to_string()),
            vmin: Some(0.0),
            vmax: Some(100.0),
            colours: None,
            bands: None,
        };
        let settings = MapSettings {
            style: Some(style),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);

        assert_eq!(gradient.get(&[0.0], None), [68, 1, 84, 255]);
        assert_eq!(gradient.get(&[100.0], None), [253, 231, 36, 255]);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_using_default() {
        let style = Style {
            vmin: Some(0.0),
            vmax: Some(100.0),
            ..Default::default()
        };
        let mut settings = MapSettings {
            style: Some(style),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);

        assert_eq!(gradient.get(&[0.0], None), [0, 0, 0, 255]);
        assert_eq!(gradient.get(&[100.0], None), [255, 255, 255, 255]);

        let mut style = Style {
            vmin: Some(0.0),
            vmax: Some(100.0),
            ..Default::default()
        };
        style.name = Some("non-existent".to_string());
        settings.style = Some(style);
        let gradient = make_gradient_from_map_settings(&settings);

        assert_eq!(gradient.get(&[0.0], None), [68, 1, 84, 255]);
        assert_eq!(gradient.get(&[100.0], None), [253, 231, 36, 255]);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_colours() {
        let style = Style {
            vmin: Some(0.0),
            vmax: Some(100.0),
            colours: Some(ColourDefinition::Colours(vec![
                (0.0, 0.0, 0.0, 1.0),
                (1.0, 1.0, 1.0, 1.0),
            ])),
            ..Default::default()
        };
        let settings = MapSettings {
            style: Some(style),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);
        assert_eq!(gradient.get(&[0.0], None), [0, 0, 0, 255]);
        assert_eq!(gradient.get(&[100.0], None), [255, 255, 255, 255]);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_colours_and_breaks() {
        let mut style = Style {
            colours: Some(ColourDefinition::Colours(vec![
                (0.0, 0.0, 0.0, 1.0),
                (1.0, 1.0, 1.0, 1.0),
            ])),
            ..Default::default()
        };
        let mut settings = MapSettings {
            style: Some(style.clone()),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);
        assert_eq!(gradient.get(&[0.5], None), [127, 127, 127, 255]);

        let colours = ColourDefinition::ColoursAndBreaks(vec![
            (0.0, (0.0, 0.0, 0.0, 1.0)),
            (0.25, (0.5, 0.5, 0.5, 1.0)),
            (1.0, (1.0, 1.0, 1.0, 1.0)),
        ]);
        style.colours = Some(colours);
        settings.style = Some(style);
        let gradient = make_gradient_from_map_settings(&settings);
        assert_eq!(gradient.get(&[0.625], None), [191, 191, 191, 255]);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_rgb() {
        let style = Style {
            colours: Some(ColourDefinition::RGB(
                [0.0, 0.0, 0.0],
                [100.0, 100.0, 100.0],
            )),
            ..Default::default()
        };
        let settings = MapSettings {
            style: Some(style.clone()),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);
        assert_eq!(
            gradient.get(&[-50.0, 50.0, 150.0], None),
            [0, 127, 255, 255]
        );
    }

    #[async_std::test]
    async fn test_style_hierarchy() {
        let style = Style {
            name: Some("viridis".to_string()),
            colours: Some(ColourDefinition::Colours(vec![
                (0.0, 0.0, 0.0, 1.0),
                (1.0, 1.0, 1.0, 1.0),
            ])),
            ..Default::default()
        };
        let settings = MapSettings {
            style: Some(style.clone()),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);
        assert_eq!(gradient.get(&[1.0], None), [253, 231, 36, 255]);
    }
}
