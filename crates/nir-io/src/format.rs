use crate::error::IoError;
use nir-ir::Graph;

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
    pub fn new(format: F, version: u32) -> Self { Self { format, version } }
    pub fn read(&self, bytes: &[u8]) -> Result<Graph, IoError> { self.format.read(bytes, self.version) }
}

impl<F: Format> Writer<F> {
    pub fn new(format: F, version: u32) -> Self { Self { format, version } }
    pub fn write(&self, g: &Graph) -> Result<Vec<u8>, IoError> { self.format.write(g, self.version) }
}
