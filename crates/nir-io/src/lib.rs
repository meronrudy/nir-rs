#![forbid(unsafe_code)]
#![deny(warnings)]

#[cfg(feature = "cbor")]
pub mod cbor;
pub mod error;
pub mod format;
#[cfg(feature = "legacy-hdf5")]
pub mod hdf5_legacy;

pub use crate::format::{Format, Reader, Writer};
