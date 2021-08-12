use crate::{
    png::{style_tile, write_rgba8, EMPTY_PNG},
    server::{state::State, SUPPORTED_FORMATS},
    tiles::{intersection, read_tile, tile2win, Tile, TILE_SIZE},
};
use ndarray::{Array, Array3};
use std::convert::Into;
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

    let style_gradient = req_map
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();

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
