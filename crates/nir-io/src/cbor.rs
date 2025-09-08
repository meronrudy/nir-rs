use crate::error::IoError;
use crate::format::Format;
use ciborium::de::from_reader;
use ciborium::ser::into_writer;
use nir-ir::Graph;

const MAGIC: &[u8] = b"NIRCBOR\x01";

pub struct CborFormat;

impl Format for CborFormat {
    fn read(&self, bytes: &[u8], _version: u32) -> Result<Graph, IoError> {
        if !bytes.starts_with(MAGIC) {
            return Err(IoError::Version("missing magic header".into()));
        }
        let mut rdr = &bytes[MAGIC.len()..];
        from_reader(&mut rdr).map_err(|e| IoError::Decode(e.to_string()))
    }

    fn write(&self, g: &Graph, _version: u32) -> Result<Vec<u8>, IoError> {
        let mut out = Vec::with_capacity(1024);
        out.extend_from_slice(MAGIC);
        into_writer(g, &mut out).map_err(|e| IoError::Encode(e.to_string()))?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use nir-ir::{Graph, GraphId, node::Node};

    #[test]
    fn roundtrip() {
        let mut g = Graph::new(GraphId::new("g"));
        g.nodes.insert("n".parse().unwrap(), Node::new("n".parse().unwrap(), "Input"));
        let fmt = CborFormat;
        let bytes = fmt.write(&g, 1).unwrap();
        let g2 = fmt.read(&bytes, 1).unwrap();
        assert_eq!(g, g2);
    }

    #[test]
    fn cbor_determinism() {
        let mut g = Graph::new("g".parse().unwrap());
        g.nodes.insert("a".parse().unwrap(), Node::new("a".parse().unwrap(), "Input"));
        g.nodes.insert("b".parse().unwrap(), Node::new("b".parse().unwrap(), "Output"));

        let fmt = CborFormat;
        let a = fmt.write(&g, 1).unwrap();
        let b = fmt.write(&g, 1).unwrap();

        let ha = Sha256::digest(&a);
        let hb = Sha256::digest(&b);
        assert_eq!(hex::encode(ha), hex::encode(hb), "CBOR bytes must be identical");
    }
}
