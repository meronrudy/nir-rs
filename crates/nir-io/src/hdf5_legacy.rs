#![allow(unused)]
use crate::error::IoError;
use crate::format::Format;
use nir_ir::Graph;

/// Read-only legacy HDF5 .nir support (stubbed)
pub struct Hdf5LegacyFormat;

impl Format for Hdf5LegacyFormat {
    fn read(&self, _bytes: &[u8], _version: u32) -> Result<Graph, IoError> {
        todo!("Map legacy HDF5 datasets/attributes to nir-ir::Graph");
    }
    fn write(&self, _g: &Graph, _version: u32) -> Result<Vec<u8>, IoError> {
        Err(IoError::Other(
            "legacy HDF5 writer is disabled (read-only)".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn legacy_read_smoke() {
        // pending: load sample HDF5 and validate mapping
    }
}
