use crate::error::IoError;
use crate::format::{read_cbor_header, write_cbor_header, Format, DEFAULT_WIRE_VERSION};
use ciborium::de::from_reader;
use ciborium::ser::into_writer;
use nir_ir::Graph;

pub struct CborFormat;

impl Format for CborFormat {
    fn read(&self, bytes: &[u8], version: u32) -> Result<Graph, IoError> {
        let (mut rdr, hdr_ver) = read_cbor_header(bytes)?;
        let req_ver_u8 = u8::try_from(version).map_err(|_| {
            IoError::Version(format!("requested version {version} out of supported u8 range"))
        })?;
        if hdr_ver != req_ver_u8 {
            return Err(IoError::Version(format!(
                "version mismatch: file has v{hdr_ver}, requested v{req_ver_u8}"
            )));
        }
        from_reader(&mut rdr).map_err(|e| IoError::Decode(e.to_string()))
    }

    fn write(&self, g: &Graph, version: u32) -> Result<Vec<u8>, IoError> {
        let ver_u8 = if version == 0 {
            DEFAULT_WIRE_VERSION
        } else {
            u8::try_from(version)
                .map_err(|_| IoError::Version(format!("version {version} not supported")))?
        };
        let mut out = Vec::with_capacity(1024);
        write_cbor_header(&mut out, ver_u8);
        into_writer(g, &mut out).map_err(|e| IoError::Encode(e.to_string()))?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nir_ir::{node::Node, Graph, GraphId};
    use sha2::{Digest, Sha256};

    #[test]
    fn roundtrip() {
        let mut g = Graph::new(GraphId::new("g"));
        g.nodes.insert(
            "n".parse().unwrap(),
            Node::new("n".parse().unwrap(), "Input"),
        );
        let fmt = CborFormat;
        let bytes = fmt.write(&g, 1).unwrap();
        let g2 = fmt.read(&bytes, 1).unwrap();
        assert_eq!(g, g2);
    }

    #[test]
    fn cbor_determinism() {
        let mut g = Graph::new("g".parse().unwrap());
        g.nodes.insert(
            "a".parse().unwrap(),
            Node::new("a".parse().unwrap(), "Input"),
        );
        g.nodes.insert(
            "b".parse().unwrap(),
            Node::new("b".parse().unwrap(), "Output"),
        );

        let fmt = CborFormat;
        let a = fmt.write(&g, 1).unwrap();
        let b = fmt.write(&g, 1).unwrap();

        let ha = Sha256::digest(&a);
        let hb = Sha256::digest(&b);
        assert_eq!(
            hex::encode(ha),
            hex::encode(hb),
            "CBOR bytes must be identical"
        );
    }

    #[test]
    fn cbor_determinism_v2() {
        let mut g = Graph::new("g".parse().unwrap());
        // include some optional EC-related fields to exercise serde layout
        g.metadata.insert("x".into(), "y".into());
        // leave tolerance/engine_hint None to keep payload minimal and stable
        g.nodes.insert(
            "a".parse().unwrap(),
            Node::new("a".parse().unwrap(), "Input"),
        );
        g.nodes.insert(
            "b".parse().unwrap(),
            Node::new("b".parse().unwrap(), "Output"),
        );

        let fmt = CborFormat;
        let a = fmt.write(&g, 2).unwrap();
        let b = fmt.write(&g, 2).unwrap();

        let ha = Sha256::digest(&a);
        let hb = Sha256::digest(&b);
        assert_eq!(
            hex::encode(ha),
            hex::encode(hb),
            "CBOR bytes must be identical for v2"
        );
    }
    #[test]
    #[ignore]
    fn cbor_golden_sha_v1() {
        // Stable fixture: one-node graph to track byte-level stability across versions.
        let mut g = Graph::new(GraphId::new("g"));
        g.nodes.insert(
            "n".parse().unwrap(),
            Node::new("n".parse().unwrap(), "Input"),
        );

        let fmt = CborFormat;
        let bytes = fmt.write(&g, 1).unwrap();
        let sha = Sha256::digest(&bytes);
        let actual = hex::encode(sha);

        // Update only when an intentional format/schema change occurs.
        // To re-bless locally: set NIR_BLESS=1 and copy the printed value below.
        const EXPECTED_HEX_V1: &str = "d3c691cb7f7971fc7bb233f50318b5a19b93cbf033c4ebcf3c0dd19d8c9f21bb";

        if std::env::var("NIR_BLESS").is_ok() {
            eprintln!("Bless this into EXPECTED_HEX_V1: {}", actual);
        } else {
            assert_eq!(
                actual, EXPECTED_HEX_V1,
                "Golden CBOR hash mismatch; if intentional, run with NIR_BLESS=1 and update the constant"
            );
        }
    }

    #[test]
    fn cbor_golden_sha_v2() {
        // Version 2 fixture (adds Units/EC readiness; header version bumped).
        let mut g = Graph::new(GraphId::new("g"));
        g.nodes.insert(
            "n".parse().unwrap(),
            Node::new("n".parse().unwrap(), "Input"),
        );

        let fmt = CborFormat;
        let bytes = fmt.write(&g, 2).unwrap();
        let sha = Sha256::digest(&bytes);
        let actual = hex::encode(sha);

        // Blessed golden hash for v2; update only on intentional format/schema changes.
        const EXPECTED_HEX_V2: &str = "dd52116bff080fd6e87b7be895eeeeca95863a98cf4ba8103d0ffe4a26b4fdea";

        if std::env::var("NIR_BLESS").is_ok() {
            eprintln!("Bless this into EXPECTED_HEX_V2: {}", actual);
        } else {
            assert_eq!(
                actual, EXPECTED_HEX_V2,
                "Golden CBOR v2 hash mismatch; if intentional, run with NIR_BLESS=1 and update the constant"
            );
        }
    }
}
