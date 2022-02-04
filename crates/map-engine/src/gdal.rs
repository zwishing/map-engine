//!Re-exports from [`gdal`] crate.
pub use gdal::{
    errors::GdalError,
    raster::{Buffer, RasterCreationOption},
    spatial_ref::SpatialRef,
    Dataset, Driver,
};
