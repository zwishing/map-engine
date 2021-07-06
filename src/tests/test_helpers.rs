use std::io::Write;
use tempfile::Builder;

pub fn create_config(temp: bool) -> String {
    let content = br#"
[
  {
    "name": "chile_optimised",
    "path": "src/tests/data/chile_optimised.tif"
  }
]
"#;
    let mut file = if temp {
        Builder::new()
            .prefix("map_engine_server_conf_")
            .suffix(".json")
            .tempfile()
            .unwrap()
    } else {
        Builder::new()
            .prefix("map_engine_server_conf_")
            .suffix(".json")
            .tempfile_in("./")
            .unwrap()
    };
    file.write_all(content).unwrap();
    let (_, path) = file.keep().unwrap();
    path.into_os_string().into_string().unwrap()
}
