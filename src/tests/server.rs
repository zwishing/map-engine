use crate::affine::GeoTransform;
use crate::png::empty_png;
use crate::server::{endpoints::get_tile, mapsettings::MapSettings, state::State};
use crate::tests::test_helpers::create_config;
use crate::tiles::Window;
use tide::http::mime;
use tide::http::StatusCode;
use tide_testing::TideTestingExt;

#[async_std::test]
async fn test_init_state() {
    let conf_path = create_config(true);
    if let Ok(state) = State::from_file(&conf_path) {
        let expected = MapSettings {
            extent: Some(Window::new(0, 0, 512, 512)),
            path: "src/tests/data/chile_optimised.tif".to_string(),
            name: "chile_optimised".to_string(),
            geotransform: Some(GeoTransform::new(&[
                152.8740565703525,
                0.0,
                -8140237.7643,
                0.0,
                -152.8740565703525,
                -4383204.95,
            ])),
            no_data_value: Some(vec![0.0]),
            style: None,
            style_custom: None,
            vmax: None,
            vmin: None,
        };
        assert_eq!(state.maps.get("chile_optimised").unwrap(), &expected);
    };
    std::fs::remove_file(conf_path).unwrap();
}

#[async_std::test]
async fn test_get_tile() {
    let conf_path = create_config(false);
    let state = State::from_file(&conf_path).unwrap();
    let mut app = tide::with_state(state);

    app.at("/:map_name/:z/:x/:y").get(get_tile);

    let mut response = app.get("/missing/0/0/0.png").await.unwrap();
    assert_eq!(response.status(), StatusCode::NotFound);
    assert_eq!(
        response.body_string().await.unwrap(),
        "The map \"missing\" does not exist"
    );

    let mut response = app.get("/missing/0/0/0.jpg").await.unwrap();
    assert_eq!(response.status(), StatusCode::NotImplemented);
    assert_eq!(
        response.body_string().await.unwrap(),
        "The extension \"jpg\" is not yet supported"
    );

    // Not intersecting tile
    let mut response = app.get("/chile_optimised/11/607/1248.png").await.unwrap();
    assert_eq!(response.status(), StatusCode::Ok);
    assert_eq!(response.content_type(), Some(mime::PNG));
    let png_data = response.body_bytes().await.unwrap();
    let empty = empty_png().unwrap();
    assert_eq!(png_data, empty);

    // Ok
    let mut response = app.get("/chile_optimised/11/608/1248.png").await.unwrap();
    assert_eq!(response.status(), StatusCode::Ok);
    assert_eq!(response.content_type(), Some(mime::PNG));
    let png_data = response.body_bytes().await.unwrap();
    assert_ne!(png_data, empty);

    std::fs::remove_file(conf_path).unwrap();
}
