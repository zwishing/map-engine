//!Re-exports from [`gdal`] crate.
pub use gdal::{
    errors::GdalError,
    raster::{Buffer, RasterCreationOption, ResampleAlg},
    spatial_ref::SpatialRef,
    Dataset, DatasetOptions, Driver, GdalOpenFlags,
};
