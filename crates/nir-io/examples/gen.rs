use nir_ir::{node::Node, Graph, GraphId};
use nir_io::Writer;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    // Construct a tiny deterministic graph
    let mut g = Graph::new(GraphId::new("g"));
    g.nodes.insert(
        "n".parse()?,
        Node::new("n".parse()?, "Input"),
    );

    // Serialize to CBOR with header/version=1
    let fmt = nir_io::cbor::CborFormat;
    let writer = Writer::new(fmt, 2);
    let bytes = writer.write(&g)?;

    // Output path (default: sample.nirc in CWD)
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "sample.nirc".to_string());

    fs::write(&out, &bytes)?;
    println!("wrote {out} ({} bytes)", bytes.len());
    Ok(())
}