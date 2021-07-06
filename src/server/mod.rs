pub mod endpoints;
pub mod mapsettings;
pub mod state;

/// Available tile formats to request.
///
/// At the moment, only PNG8 tiles are supported.
pub const SUPPORTED_FORMATS: &[&str] = &["png"];
