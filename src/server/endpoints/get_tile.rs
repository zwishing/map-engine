use crate::server::{state::State, SUPPORTED_FORMATS};
use crate::{
    cmap::viridis,
    png::{style_tile, write_rgba8},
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

    let win = tile2win(&tile, &req_map.geotransform.as_ref().unwrap()).expect("Invalid tile");
    if intersection(&[win, req_map.extent.unwrap()]).is_none() {
        info!(
            "{:?} does not intersect {}. Returning empty {}",
            tile, map_name, ext
        );
        return Ok(Response::builder(StatusCode::Ok)
            .content_type(mime::PNG)
            .body(req.state().empty_png.clone()));
    }

    info!("Processing {:?} ({:?}) for {:?}", tile, ext, map_name);
    let path = Path::new(&req_map.path);

    // TODO: Deal with error
    let arr: Array2<f64> = read_tile(&path, &tile, None).unwrap();

    let band = 1;
    let no_data_value = req_map.no_data_value.as_ref().unwrap()[band - 1];
    let styled = style_tile(arr, viridis(0.0, 27412.0), no_data_value);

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
