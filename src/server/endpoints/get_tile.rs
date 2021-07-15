use crate::cmap;
use crate::server::{mapsettings::MapSettings, state::State, SUPPORTED_FORMATS};
use crate::{
    png::{style_tile, write_rgba8, EMPTY_PNG},
    tiles::{intersection, read_tile, tile2win, Tile},
};
use ndarray::Array2;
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
    let path = Path::new(&req_map.path);

    // TODO: Deal with error
    let arr: Array2<f64> = read_tile(path, &tile, None).unwrap();

    let style_gradient = make_gradient_from_map_settings(req_map);
    let band = 1;
    let no_data_value = req_map.no_data_value.as_ref().unwrap()[band - 1];
    let styled = style_tile(arr, style_gradient, no_data_value);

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

pub fn make_gradient_from_map_settings(req_map: &MapSettings) -> cmap::GradientLinearRGBA {
    // TODO: These values should be calculated from the raster instead of being
    // hardcoded here.
    let vmin = req_map.vmin.unwrap_or(0.0f64);
    let vmax = req_map.vmax.unwrap_or(27412.0f64);

    let style = &req_map.style;
    let style_function = if let Some(style) = style {
        match &style[..] {
            "viridis" => cmap::viridis,
            "inferno" => cmap::inferno,
            _ => cmap::viridis,
        }
    } else {
        cmap::viridis
    };

    let style_custom = &req_map.style_custom;

    if let Some(style_custom) = style_custom {
        cmap::make_gradient(vmin, vmax, &style_custom[..])
    } else {
        style_function(vmin, vmax)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use palette::rgb::Rgb;
    use palette::Alpha;

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_inferno() {
        let mut settings = MapSettings::default();
        settings.style = Some(String::from("inferno"));
        settings.vmin = Some(0.0);
        settings.vmax = Some(100.0);

        let gradient = make_gradient_from_map_settings(&settings);
        let expected = crate::cmap::inferno(0.0, 100.0);

        assert_eq!(expected.get(0.0), gradient.get(0.0));
        assert_eq!(expected.get(100.0), gradient.get(100.0));

        let start = Alpha::<Rgb<_, _>, _>::new(0.001462, 0.000466, 0.013866, 1.);
        assert_eq!(gradient.get(0.0), start);

        let end = Alpha::<Rgb<_, _>, _>::new(0.988362f64, 0.998364, 0.644924, 1.);
        assert_eq!(gradient.get(100.0), end);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_viridis() {
        let mut settings = MapSettings::default();
        settings.style = Some(String::from("viridis"));
        settings.vmin = Some(0.0);
        settings.vmax = Some(100.0);

        let gradient = make_gradient_from_map_settings(&settings);

        let start = Alpha::<Rgb<_, _>, _>::new(0.267004, 0.004874, 0.329415, 1.);
        assert_eq!(gradient.get(0.0), start);

        let end = Alpha::<Rgb<_, _>, _>::new(0.993248, 0.906157, 0.143936, 1.);
        assert_eq!(gradient.get(100.0), end);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_using_default() {
        let mut settings = MapSettings::default();
        settings.vmin = Some(0.0);
        settings.vmax = Some(100.0);

        let gradient = make_gradient_from_map_settings(&settings);

        let start = Alpha::<Rgb<_, _>, _>::new(0.267004, 0.004874, 0.329415, 1.);
        assert_eq!(gradient.get(0.0), start);
        let end = Alpha::<Rgb<_, _>, _>::new(0.993248, 0.906157, 0.143936, 1.);
        assert_eq!(gradient.get(100.0), end);

        settings.style = Some(String::from("non-existent"));
        let gradient = make_gradient_from_map_settings(&settings);

        let start = Alpha::<Rgb<_, _>, _>::new(0.267004, 0.004874, 0.329415, 1.);
        assert_eq!(gradient.get(0.0), start);
        let end = Alpha::<Rgb<_, _>, _>::new(0.993248, 0.906157, 0.143936, 1.);
        assert_eq!(gradient.get(100.0), end);
    }

    #[async_std::test]
    async fn test_make_gradient_from_map_settings_style_custom() {
        let settings = MapSettings {
            style_custom: Some(vec![(0.0, 0.0, 0.0, 1.0), (1.0, 1.0, 1.0, 1.0)]),
            vmin: Some(0.0),
            vmax: Some(100.0),
            ..Default::default()
        };

        let gradient = make_gradient_from_map_settings(&settings);
        let start = Alpha::<Rgb<_, _>, _>::new(0.0, 0.0, 0.0, 1.0);
        assert_eq!(gradient.get(0.0), start);
        let end = Alpha::<Rgb<_, _>, _>::new(1.0, 1.0, 1.0, 1.0);
        assert_eq!(gradient.get(100.0), end);
    }
}
