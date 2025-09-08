#![forbid(unsafe_code)]
#![deny(warnings)]

pub mod error;
pub mod format;
#[cfg(feature = "cbor")]
pub mod cbor;
#[cfg(feature = "legacy-hdf5")]
pub mod hdf5_legacy;

pub use crate::format::{Format, Reader, Writer};
