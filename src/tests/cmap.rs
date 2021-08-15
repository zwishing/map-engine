use crate::cmap::{viridis, ColourDefinition, Composite, HandleGet};
use crate::rgba_components::RgbaComponents;
use crate::server::mapsettings::{MapSettings, Style};

use serde::Deserialize;

#[test]
fn test_new_rgb_composite() {
    let comp = Composite::new_rgb_composite(vec![0.0, 0.0, 0.0], vec![1.0, 1.0, 1.0]);
    assert_eq!(comp.get(&[0.5, 0.5, 0.5], None), [127, 127, 127, 255])
}

#[test]
fn test_new_gradient() {
    let comp = Composite::new_gradient(0.0, 1., &viridis);
    assert_eq!(comp.get(&[0., 0., 0.], None), [68, 1, 84, 255])
}

#[test]
fn test_new_gradient_with_breaks() {
    let comp = Composite::new_gradient_with_breaks(vec![
        (0., RgbaComponents(0., 0., 0., 1.)),
        (0.75, RgbaComponents(0.5, 0.5, 0.5, 1.)),
        (1., RgbaComponents(1., 1., 1., 1.)),
    ]);
    assert_eq!(comp.get(&[0.75], None), [127, 127, 127, 255])
}

#[test]
fn test_new_custom_gradient() {
    let comp = Composite::new_custom_gradient(
        0.,
        1.,
        vec![
            RgbaComponents(0., 0., 0., 1.),
            RgbaComponents(0.5, 0.5, 0.5, 1.),
            RgbaComponents(1., 1., 1., 1.),
        ],
    );
    assert_eq!(comp.get(&[0.5], None), [127, 127, 127, 255])
}

#[test]
fn test_new_discrete_palette() {
    let comp = Composite::new_discrete_palette(vec![
        (1, RgbaComponents(0., 0., 0., 1.)),
        (2, RgbaComponents(1., 1., 1., 1.)),
    ]);

    assert_eq!(comp.get(&[1.0], None), [0, 0, 0, 255]);
    assert_eq!(comp.get(&[2.0], None), [255, 255, 255, 255]);
    assert_eq!(comp.get(&[3.0], None), [0, 0, 0, 0]);
}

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

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();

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

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();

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

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();

    assert_eq!(gradient.get(&[0.0], None), [0, 0, 0, 255]);
    assert_eq!(gradient.get(&[100.0], None), [255, 255, 255, 255]);

    let mut style = Style {
        vmin: Some(0.0),
        vmax: Some(100.0),
        ..Default::default()
    };
    style.name = Some("non-existent".to_string());
    settings.style = Some(style);
    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();

    assert_eq!(gradient.get(&[0.0], None), [68, 1, 84, 255]);
    assert_eq!(gradient.get(&[100.0], None), [253, 231, 36, 255]);
}

#[async_std::test]
async fn test_make_gradient_from_map_settings_colours() {
    let style = Style {
        vmin: Some(0.0),
        vmax: Some(100.0),
        colours: Some(ColourDefinition::Colours(vec![
            RgbaComponents(0.0, 0.0, 0.0, 1.0),
            RgbaComponents(1.0, 1.0, 1.0, 1.0),
        ])),
        ..Default::default()
    };
    let settings = MapSettings {
        style: Some(style),
        ..Default::default()
    };

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();
    assert_eq!(gradient.get(&[0.0], None), [0, 0, 0, 255]);
    assert_eq!(gradient.get(&[100.0], None), [255, 255, 255, 255]);
}

#[async_std::test]
async fn test_make_gradient_from_map_settings_colours_and_breaks() {
    let mut style = Style {
        colours: Some(ColourDefinition::Colours(vec![
            RgbaComponents(0.0, 0.0, 0.0, 1.0),
            RgbaComponents(1.0, 1.0, 1.0, 1.0),
        ])),
        ..Default::default()
    };
    let mut settings = MapSettings {
        style: Some(style.clone()),
        ..Default::default()
    };

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();
    assert_eq!(gradient.get(&[0.5], None), [127, 127, 127, 255]);

    let colours = ColourDefinition::ColoursAndBreaks(vec![
        (0.0, RgbaComponents(0.0, 0.0, 0.0, 1.0)),
        (0.25, RgbaComponents(0.5, 0.5, 0.5, 1.0)),
        (1.0, RgbaComponents(1.0, 1.0, 1.0, 1.0)),
    ]);
    style.colours = Some(colours);
    settings.style = Some(style);
    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();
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

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();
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
            RgbaComponents(0.0, 0.0, 0.0, 1.0),
            RgbaComponents(1.0, 1.0, 1.0, 1.0),
        ])),
        ..Default::default()
    };
    let settings = MapSettings {
        style: Some(style.clone()),
        ..Default::default()
    };

    let gradient: Composite = settings
        .style
        .as_ref()
        .expect("Style not availble in MapSettings")
        .into();
    assert_eq!(gradient.get(&[1.0], None), [253, 231, 36, 255]);
}

#[async_std::test]
async fn test_config_is_deserialized() {
    let config0 = r#"
{
  "name": "name",
  "path": "file.tif",
  "style": {
    "colours": [
      [0.0, [0.82, 0.82, 0.82, 1.0]],
      [5.0, [0.98, 0.941, 0.42, 1.0]]
    ],
    "bands": [1]
  }
}"#;
    let settings: MapSettings = serde_json::from_str(config0).unwrap();

    let expected = &ColourDefinition::ColoursAndBreaks(vec![
        (0.0, RgbaComponents(0.82, 0.82, 0.82, 1.)),
        (5.0, RgbaComponents(0.98, 0.941, 0.42, 1.)),
    ]);

    assert_eq!(
        settings.style.as_ref().unwrap().colours.as_ref().unwrap(),
        expected
    );
}

#[async_std::test]
async fn test_config_is_deserialized_when_using_hex_strings() {
    #[derive(Deserialize)]
    struct ColorDefinition {
        color: RgbaComponents,
    }
    let color_hex = r##"
{
  "color": "#0000ffff"
}"##;
    let color_components = r##"
{
  "color": [1.0, 1.0, 1.0, 1.0]
}"##;

    let c = RgbaComponents::from_str("#0000ffff").unwrap();
    assert_eq!(c, RgbaComponents(0.0, 0.0, 1.0, 1.0));

    let color_components_deserialized: ColorDefinition =
        serde_json::from_str(color_components).unwrap();
    assert_eq!(
        color_components_deserialized.color,
        RgbaComponents(1.0, 1.0, 1.0, 1.0)
    );

    let color_hex_deserialized: ColorDefinition = serde_json::from_str(color_hex).unwrap();
    assert_eq!(
        color_hex_deserialized.color,
        RgbaComponents(0.0, 0.0, 1.0, 1.0)
    )
}

#[async_std::test]
async fn test_config_map_settings_is_deserialized_when_using_hex_strings() {
    let config0 = r##"
{
  "name": "name",
  "path": "file.tif",
  "style": {
    "colours": [
      [0.0, "#0000ffff"],
      [1.0, "#00ff00ff"]
    ],
    "bands": [1]
  }
}"##;
    let settings: MapSettings = serde_json::from_str(config0).unwrap();

    let expected = &ColourDefinition::ColoursAndBreaks(vec![
        (0.0, RgbaComponents(0.82, 0.82, 0.82, 1.)),
        (5.0, RgbaComponents(0.98, 0.941, 0.42, 1.)),
    ]);

    assert_eq!(
        settings.style.as_ref().unwrap().colours.as_ref().unwrap(),
        expected
    );
}
