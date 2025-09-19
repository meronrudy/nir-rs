use crate::error::IoError;
use nir_ir::Graph;

/// Magic prefix for CBOR-encoded NIR files (without the version byte).
/// The on-disk header is: MAGIC_CBOR_PREFIX (7 bytes) followed by a single
/// version byte. Current default version is 1.
pub const MAGIC_CBOR_PREFIX: &[u8] = b"NIRCBOR";
pub const DEFAULT_WIRE_VERSION: u8 = 2;

/// Write a simple header consisting of a magic prefix and one-byte version.
pub fn write_simple_header(out: &mut Vec<u8>, magic_prefix: &[u8], version: u8) {
    out.extend_from_slice(magic_prefix);
    out.push(version);
}

/// Read and validate a simple header consisting of magic prefix + one-byte version.
/// Returns the remaining slice after the header and the parsed version byte.
pub fn read_simple_header<'a>(
    bytes: &'a [u8],
    magic_prefix: &[u8],
) -> Result<(&'a [u8], u8), IoError> {
    let need = magic_prefix.len() + 1;
    if bytes.len() < need {
        return Err(IoError::Version("file too small for header".into()));
    }
    if &bytes[..magic_prefix.len()] != magic_prefix {
        return Err(IoError::Version("unrecognized magic prefix".into()));
    }
    let ver = bytes[magic_prefix.len()];
    Ok((&bytes[need..], ver))
}

/// Convenience helpers specific to CBOR flavor
pub fn write_cbor_header(out: &mut Vec<u8>, version: u8) {
    write_simple_header(out, MAGIC_CBOR_PREFIX, version);
}

pub fn read_cbor_header<'a>(bytes: &'a [u8]) -> Result<(&'a [u8], u8), IoError> {
    read_simple_header(bytes, MAGIC_CBOR_PREFIX)
}

pub trait Format {
    fn read(&self, bytes: &[u8], version: u32) -> Result<Graph, IoError>;
    fn write(&self, g: &Graph, version: u32) -> Result<Vec<u8>, IoError>;
}

pub struct Reader<F: Format> {
    pub format: F,
    pub version: u32,
}

pub struct Writer<F: Format> {
    pub format: F,
    pub version: u32,
}

impl<F: Format> Reader<F> {
    pub fn new(format: F, version: u32) -> Self {
        Self { format, version }
    }
    pub fn read(&self, bytes: &[u8]) -> Result<Graph, IoError> {
        self.format.read(bytes, self.version)
    }
}

impl<F: Format> Writer<F> {
    pub fn new(format: F, version: u32) -> Self {
        Self { format, version }
    }
    pub fn write(&self, g: &Graph) -> Result<Vec<u8>, IoError> {
        self.format.write(g, self.version)
    }
}
