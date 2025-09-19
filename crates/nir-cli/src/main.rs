#![forbid(unsafe_code)]

use std::fs;
#[cfg(feature = "legacy-hdf5")]
use std::io::Write;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use sha2::{Digest, Sha256};

use nir_io::{Reader, Writer};
use nir_ir::Graph;
use nir_ir::ec::{EngineMode, QuantityF64, TolerancePolicy};
use nir_ec::simulate;

/// CLI for working with NIR files and graphs.
#[derive(Parser, Debug)]
#[command(name = "nir-cli")]
#[command(about = "CLI for nir-rs", version, author)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Validate a NIR file (structural checks, deterministic traversal)
    Validate {
        /// Input file path (CBOR .nirc unless --format specifies otherwise)
        input: PathBuf,
        /// Input format selector
        #[arg(long, value_enum, default_value_t = FormatOpt::Auto)]
        format: FormatOpt,
    },

    /// Print the contents of a graph (pretty JSON or structural summary)
    Cat {
        /// Input file path (CBOR .nirc unless --format specifies otherwise)
        input: PathBuf,
        /// Print entire graph as pretty JSON
        #[arg(long)]
        json: bool,
        /// Print structural summary (nodes/edges/ports). Default when --json is not set.
        #[arg(long)]
        summary: bool,
        /// Input format selector
        #[arg(long, value_enum, default_value_t = FormatOpt::Auto)]
        format: FormatOpt,
    },

    /// Check read->write->read determinism and equality; prints SHA256 of bytes
    RoundtripCheck {
        /// Input file path (CBOR .nirc)
        input: PathBuf,
        /// Input format selector
        #[arg(long, value_enum, default_value_t = FormatOpt::Auto)]
        format: FormatOpt,
    },

    /// Simulate using UEC adapters (event-driven or fixed-dt)
    Simulate {
        /// Input model file path (.nirc)
        input: PathBuf,
        /// Simulation mode: event-driven or fixed-dt
        #[arg(long, value_enum, default_value_t = SimMode::Event)]
        mode: SimMode,
        /// Fixed step size (seconds) for fixed-dt mode
        #[arg(long, default_value = "1e-4")]
        dt: f64,
        /// Allowed timing deviation vs event-driven (seconds)
        #[arg(long, default_value = "1e-5")]
        eps_time: f64,
        /// Maximum simulation time (seconds)
        #[arg(long, default_value = "1.0")]
        max_time: f64,
        /// Optional path to write the trace JSON
        #[arg(long)]
        trace_out: Option<PathBuf>,
    },

    /// Compare event-driven vs fixed-dt and report deviations
    Compare {
        /// Input model file path (.nirc)
        input: PathBuf,
        /// Fixed step size (seconds)
        #[arg(long, default_value = "1e-4")]
        dt: f64,
        /// Allowed timing deviation (seconds)
        #[arg(long, default_value = "1e-5")]
        eps_time: f64,
        /// Maximum simulation time (seconds)
        #[arg(long, default_value = "1.0")]
        max_time: f64,
        /// Optional path to write the event-driven trace JSON
        #[arg(long)]
        trace_out_event: Option<PathBuf>,
        /// Optional path to write the fixed-dt trace JSON
        #[arg(long)]
        trace_out_dt: Option<PathBuf>,
    },

    /// Convert formats (currently legacy HDF5 -> CBOR). Requires feature: legacy-hdf5.
    #[cfg(feature = "legacy-hdf5")]
    Convert {
        /// Input legacy file (.nir HDF5)
        input: PathBuf,
        /// Output CBOR file (.nirc)
        output: PathBuf,
    },
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
enum FormatOpt {
    /// Detect by header/magic when possible; otherwise defaults to CBOR
    Auto,
    /// Canonical CBOR-based NIR format (.nirc)
    Cbor,
    /// Legacy HDF5 reader (requires legacy-hdf5 feature)
    #[cfg(feature = "legacy-hdf5")]
    LegacyHdf5,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate { input, format } => cmd_validate(input, format),
        Commands::Cat {
            input,
            json,
            summary,
            format,
        } => cmd_cat(input, json, summary, format),
        Commands::RoundtripCheck { input, format } => cmd_roundtrip(input, format),
        Commands::Simulate { input, mode, dt, eps_time, max_time, trace_out } => {
            cmd_simulate(input, mode, dt, eps_time, max_time, trace_out)
        }
        Commands::Compare { input, dt, eps_time, max_time, trace_out_event, trace_out_dt } => {
            cmd_compare(input, dt, eps_time, max_time, trace_out_event, trace_out_dt)
        }
        #[cfg(feature = "legacy-hdf5")]
        Commands::Convert { input, output } => cmd_convert(input, output),
    }
}

fn cmd_validate(input: PathBuf, fmt: FormatOpt) -> Result<()> {
    let g = load_graph(input, fmt).context("failed to load graph")?;
    g.validate().context("graph validation failed")?;
    // Machine-friendly output by default
    println!("OK");
    Ok(())
}

fn cmd_cat(input: PathBuf, json: bool, summary: bool, fmt: FormatOpt) -> Result<()> {
    let g = load_graph(input, fmt).context("failed to load graph")?;
    if json {
        let s = serde_json::to_string_pretty(&g).context("serialize JSON")?;
        println!("{s}");
        return Ok(());
    }
    // default summary if nothing else is requested
    if summary || !json {
        print_summary(&g);
    }
    Ok(())
}

fn cmd_roundtrip(input: PathBuf, fmt: FormatOpt) -> Result<()> {
    let g = load_graph(input, fmt).context("failed to load graph")?;

    // write back to bytes
    let fmt = nir_io::cbor::CborFormat;
    let writer = Writer::new(fmt, 2);
    let bytes = writer.write(&g).context("CBOR write")?;

    // compute sha
    let sha = Sha256::digest(&bytes);
    let hex = hex::encode(sha);

    // read again
    let fmt = nir_io::cbor::CborFormat;
    let reader = Reader::new(fmt, 2);
    let g2 = reader.read(&bytes).context("CBOR read-back")?;

    if g != g2 {
        bail!("roundtrip mismatch");
    }

    println!("OK sha256={hex}");
    Ok(())
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
enum SimMode {
    Event,
    Dt,
}

impl From<SimMode> for EngineMode {
    fn from(m: SimMode) -> Self {
        match m {
            SimMode::Event => EngineMode::EventDriven,
            SimMode::Dt => EngineMode::FixedDt,
        }
    }
}

fn cmd_simulate(input: PathBuf, mode: SimMode, dt: f64, eps_time: f64, max_time: f64, trace_out: Option<PathBuf>) -> Result<()> {
    let g = load_graph(input, FormatOpt::Auto).context("failed to load graph")?;
    let pol = TolerancePolicy {
        dt: QuantityF64::seconds(dt),
        epsilon_time: QuantityF64::seconds(eps_time),
        epsilon_state: None,
    };
    let engine_mode: EngineMode = mode.into();
    let trace = simulate(&g, engine_mode, &pol, QuantityF64::seconds(max_time))
        .context("simulate")?;

    if let Some(path) = trace_out {
        let json = serde_json::to_vec_pretty(&trace).context("serialize trace json")?;
        fs::write(&path, &json).with_context(|| format!("write {:?}", path))?;
        println!("trace_out={:?}", path);
    } else {
        // Deterministic, machine-friendly output to stdout
        println!("engine={}", trace.engine);
        println!("mode={}", trace.mode);
        println!("graph={}", trace.graph_id);
        println!("nodes={}", trace.nodes);
        println!("edges={}", trace.edges);
        for line in trace.lines {
            println!("{line}");
        }
    }
    Ok(())
}

fn cmd_compare(input: PathBuf, dt: f64, eps_time: f64, max_time: f64, trace_out_event: Option<PathBuf>, trace_out_dt: Option<PathBuf>) -> Result<()> {
    let g = load_graph(input, FormatOpt::Auto).context("failed to load graph")?;
    let pol = TolerancePolicy {
        dt: QuantityF64::seconds(dt),
        epsilon_time: QuantityF64::seconds(eps_time),
        epsilon_state: None,
    };
    let max_t = QuantityF64::seconds(max_time);

    let tr_event = simulate(&g, EngineMode::EventDriven, &pol, max_t).context("simulate event")?;
    let tr_dt = simulate(&g, EngineMode::FixedDt, &pol, max_t).context("simulate fixed-dt")?;

    if let Some(p) = trace_out_event {
        let json = serde_json::to_vec_pretty(&tr_event).context("serialize event trace")?;
        fs::write(&p, &json).with_context(|| format!("write {:?}", p))?;
        println!("trace_out_event={:?}", p);
    }
    if let Some(p) = trace_out_dt {
        let json = serde_json::to_vec_pretty(&tr_dt).context("serialize dt trace")?;
        fs::write(&p, &json).with_context(|| format!("write {:?}", p))?;
        println!("trace_out_dt={:?}", p);
    }

    // Compute simple timing deviation from reported t_end_s keys in traces
    fn parse_kv_f64(lines: &[String], key: &str) -> Option<f64> {
        let prefix = format!("{key}=");
        for s in lines {
            if let Some(rest) = s.strip_prefix(&prefix) {
                // strip potential units/comments after number (not expected yet)
                if let Ok(v) = rest.trim().parse::<f64>() {
                    return Some(v);
                }
            }
        }
        None
    }

    let t_event = parse_kv_f64(&tr_event.lines, "t_end_s").unwrap_or(max_time);
    let t_dt = parse_kv_f64(&tr_dt.lines, "t_end_s").unwrap_or(max_time);
    let dev_time = (t_event - t_dt).abs();
    let pass = dev_time <= eps_time;

    println!("compare: graph={}", g.id);
    println!("event: engine={} nodes={} edges={}", tr_event.engine, tr_event.nodes, tr_event.edges);
    println!("fixed: engine={} nodes={} edges={}", tr_dt.engine, tr_dt.nodes, tr_dt.edges);
    println!("policy: dt_s={:.6} eps_time_s={:.6}", dt, eps_time);
    println!("max_time_s={:.6}", max_time);
    println!(
        "result={} dev_time={:.6} dev_state={}",
        if pass { "PASS" } else { "FAIL" },
        dev_time,
        0 // state deviation placeholder until structured numeric traces are available
    );
    Ok(())
}

#[cfg(feature = "legacy-hdf5")]
fn cmd_convert(input: PathBuf, output: PathBuf) -> Result<()> {
    // Read legacy
    let bytes = fs::read(&input).with_context(|| format!("read input {:?}", input))?;
    let fmt_in = nir_io::hdf5_legacy::Hdf5LegacyFormat;
    let reader = Reader::new(fmt_in, 1);
    // NOTE: hdf5 legacy reader is currently a stub; this will panic until implemented.
    let g = reader
        .read(&bytes)
        .with_context(|| format!("parse legacy HDF5 {:?}", input))?;

    // Write CBOR
    let fmt_out = nir_io::cbor::CborFormat;
    let writer = Writer::new(fmt_out, 1);
    let out_bytes = writer.write(&g).context("serialize CBOR")?;

    // Atomic write
    write_atomic(&output, &out_bytes).with_context(|| format!("write {:?}", output))?;
    println!("OK wrote {:?}", output);
    Ok(())
}

fn load_graph(path: PathBuf, fmt: FormatOpt) -> Result<Graph> {
    let bytes = fs::read(&path).with_context(|| format!("read {:?}", path))?;

    match fmt {
        FormatOpt::Auto | FormatOpt::Cbor => {
            // CBOR has header; Auto will try CBOR first.
            let is_auto = matches!(fmt, FormatOpt::Auto);
            let cbor = nir_io::cbor::CborFormat;
            let reader = Reader::new(cbor, 2);
            match reader.read(&bytes) {
                Ok(g) => Ok(g),
                Err(e) => {
                    if is_auto {
                        // If we had other formats, try them here before failing.
                        bail!("auto-detect failed (tried CBOR): {e}");
                    } else {
                        bail!("CBOR read failed: {e}");
                    }
                }
            }
        }
        #[cfg(feature = "legacy-hdf5")]
        FormatOpt::LegacyHdf5 => {
            let legacy = nir_io::hdf5_legacy::Hdf5LegacyFormat;
            let reader = Reader::new(legacy, 1);
            let g = reader.read(&bytes)?;
            Ok(g)
        }
        #[allow(unreachable_patterns)]
        _ => bail!("requested format not supported in this build"),
    }
}

fn print_summary(g: &Graph) {
    // Deterministic summary; no ANSI by default
    println!("graph: {}", g.id);
    println!("nodes: {}", g.nodes.len());
    println!("edges: {}", g.edges.len());
    println!("inputs: {}", g.inputs.len());
    println!("outputs: {}", g.outputs.len());
    if !g.metadata.is_empty() {
        println!("metadata-keys: {}", g.metadata.len());
    }

    // Show first few nodes in deterministic order (lexicographic on NodeId)
    let mut ids: Vec<_> = g.nodes.keys().cloned().collect();
    ids.sort();
    let preview = ids.iter().take(10).collect::<Vec<_>>();
    if !preview.is_empty() {
        print!("node-preview:");
        for nid in preview {
            print!(" {}", nid);
        }
        println!();
    }
}

/// Simple atomic write helper: write to tmp path then rename.
#[cfg(feature = "legacy-hdf5")]
fn write_atomic(path: &PathBuf, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f =
            fs::File::create(&tmp).with_context(|| format!("create tmp {:?}", tmp))?;
        f.write_all(bytes)
            .with_context(|| format!("write tmp {:?}", tmp))?;
        f.flush().ok(); // best-effort
    }
    fs::rename(&tmp, path).with_context(|| {
        format!(
            "rename tmp {:?} -> final {:?}",
            tmp.file_name().unwrap_or_default(),
            path.file_name().unwrap_or_default()
        )
    })?;
    Ok(())
}
