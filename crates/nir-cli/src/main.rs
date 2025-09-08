#![forbid(unsafe_code)]
#![deny(warnings)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use nir_io::{cbor::CborFormat, Reader, Writer};
use nir_ir::{Graph, GraphId, node::Node};
use std::{fs, path::PathBuf};

#[derive(Parser)]
#[command(name = "nir-cli")]
#[command(about = "NIR determinism-first CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Validate a canonical CBOR NIR file
    Validate { input: PathBuf },
    /// Convert legacy HDF5 to canonical CBOR (placeholder)
    #[cfg(feature = "legacy-hdf5")]
    FromHdf5 { input: PathBuf, output: PathBuf },
    /// Write a tiny sample to CBOR (determinism demo)
    ToCbor { output: PathBuf },
    /// Info summary
    Info { input: PathBuf },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Validate { input } => {
            let bytes = fs::read(&input)?;
            let r = Reader::new(CborFormat, 1);
            let _g = r.read(&bytes)?;
            println!("OK: {}", input.display());
        }
        #[cfg(feature = "legacy-hdf5")]
        Cmd::FromHdf5 { input: _, output: _ } => {
            todo!("Implement legacy HDF5 -> CBOR");
        }
        Cmd::ToCbor { output } => {
            let mut g = Graph::new(GraphId::new("demo"));
            g.nodes.insert("n".parse().unwrap(), Node::new("n".parse().unwrap(), "Input"));
            let w = Writer::new(CborFormat, 1);
            let bytes = w.write(&g)?;
            fs::write(&output, bytes)?;
            println!("Wrote {}", output.display());
        }
        Cmd::Info { input } => {
            let bytes = fs::read(&input)?;
            let r = Reader::new(CborFormat, 1);
            let g = r.read(&bytes)?;
            println!("Graph: {}", g.id);
            println!("Nodes: {}", g.nodes.len());
            println!("Edges: {}", g.edges.len());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use assert_cmd::Command;

    #[test]
    fn help_works() {
        let mut cmd = Command::cargo_bin("nir-cli").unwrap();
        cmd.arg("--help").assert().success();
    }
}
