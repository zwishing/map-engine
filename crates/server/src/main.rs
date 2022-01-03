/*!
An HTTP tile server.

It serves tiles following the XYZ scheme (e.g. http://{host}/{map_name}/{z}/{x}/{y}.{ext}).

The sources should be defined in a json config file like this:

```json
[
    {
        "name": "chile_optimised",
        "path": "/path/to/file.tif",
        "style": "inferno",
        "style_custom": [
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0, 1.0]
        ],
        "vmin": 0.0,
        "vmax": 27412.0
    }
]
```

that should be passed as a parameter when running the server:

```bash
map_engine_server --config config_file.json
```
*/
#[macro_use]
extern crate log;

#[cfg(test)]
mod tests;

mod endpoints;
mod mapsettings;
mod state;

use crate::{
    endpoints::{get_tile, preview},
    state::State,
};
use clap::{crate_authors, crate_name, crate_version, App, Arg};
use dotenv::dotenv;
use std::env;
use tide::{Request, Response, Server, StatusCode};

#[async_std::main]
async fn main() -> tide::Result<()> {
    dotenv().ok();
    pretty_env_logger::init();

    let matches = App::new(crate_name!())
        .version(crate_version!())
        .author(crate_authors!("\n"))
        .arg(
            Arg::with_name("config")
                .short("c")
                .long("config")
                .required(true)
                .value_name("FILE")
                .help("Path to config file")
                .takes_value(true),
        )
        .get_matches();

    let conf_path = matches.value_of("config").expect("No config file provided");

    let host = env::var("MAP_ENGINE_HOST").unwrap_or_else(|_| String::from("127.0.0.1"));
    let port = env::var("MAP_ENGINE_PORT").unwrap_or_else(|_| String::from("8080"));

    let app = create_app(conf_path).await;
    app.listen(format!("{}:{}", host, port)).await?;

    Ok(())
}

async fn create_app(conf_path: &str) -> Server<State> {
    let state = State::from_file(conf_path).unwrap();
    let mut app = tide::with_state(state);

    app.at("/favicon.ico").get(favicon);
    app.at("/:map_name").get(preview);
    app.at("/:map_name/").get(preview);
    app.at("/:map_name/:z/:x/:y").get(get_tile);

    app
}

async fn favicon(_: Request<State>) -> tide::Result<impl Into<Response>> {
    Ok(Response::builder(StatusCode::NotFound))
}
