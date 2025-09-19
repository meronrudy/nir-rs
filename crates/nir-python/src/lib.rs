#![forbid(unsafe_code)]
#![deny(warnings)]

#[cfg(feature = "extension-module")]
use pyo3::prelude::*;

#[cfg(feature = "extension-module")]
#[pyfunction]
fn load_cbor(path: &str) -> PyResult<String> {
    use nir_io::{cbor::CborFormat, Reader};
    use std::fs;
    let bytes = fs::read(path).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    let r = Reader::new(CborFormat, 2);
    let g = r
        .read(&bytes)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(format!("Graph(id={}, nodes={})", g.id, g.nodes.len()))
}

#[cfg(feature = "extension-module")]
#[pyfunction]
fn dump_cbor(path: &str) -> PyResult<()> {
    use nir_io::{cbor::CborFormat, Writer};
    use nir_ir::{node::Node, Graph, GraphId};
    use std::fs;
    let mut g = Graph::new(GraphId::new("demo"));
    g.nodes.insert(
        "n".parse().unwrap(),
        Node::new("n".parse().unwrap(), "Input"),
    );
    let w = Writer::new(CborFormat, 2);
    let bytes = w
        .write(&g)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    fs::write(path, bytes).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    Ok(())
}

#[cfg(feature = "extension-module")]
#[pyfunction]
fn simulate(path: &str, mode: &str, dt: f64, eps_time: f64, max_time: f64) -> PyResult<String> {
    use nir_ec::{simulate as ec_simulate};
    use nir_ir::ec::{EngineMode, QuantityF64, TolerancePolicy};
    use nir_io::{cbor::CborFormat, Reader};
    use std::fs;

    let bytes = fs::read(path).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    let r = Reader::new(CborFormat, 2);
    let g = r
        .read(&bytes)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    let engine_mode = match mode.to_ascii_lowercase().as_str() {
        "event" | "event-driven" => EngineMode::EventDriven,
        "dt" | "fixed-dt" => EngineMode::FixedDt,
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "mode must be 'event' or 'dt'",
            ))
        }
    };

    let pol = TolerancePolicy {
        dt: QuantityF64::seconds(dt),
        epsilon_time: QuantityF64::seconds(eps_time),
        epsilon_state: None,
    };
    let trace = ec_simulate(&g, engine_mode, &pol, QuantityF64::seconds(max_time))
        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
    let json = serde_json::to_string(&trace)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(json)
}

#[cfg(feature = "extension-module")]
#[pyfunction]
fn compare(path: &str, dt: f64, eps_time: f64, max_time: f64) -> PyResult<String> {
    use nir_ec::{simulate as ec_simulate};
    use nir_ir::ec::{EngineMode, QuantityF64, TolerancePolicy};
    use nir_io::{cbor::CborFormat, Reader};
    use std::fs;
    use serde::Serialize;

    #[derive(Serialize)]
    struct CompareOut {
        event: nir_ec::Trace,
        fixed: nir_ec::Trace,
        dev_time: f64,
        pass: bool,
    }

    let bytes = fs::read(path).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    let r = Reader::new(CborFormat, 2);
    let g = r
        .read(&bytes)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    let pol = TolerancePolicy {
        dt: QuantityF64::seconds(dt),
        epsilon_time: QuantityF64::seconds(eps_time),
        epsilon_state: None,
    };
    let max_t = QuantityF64::seconds(max_time);

    let tr_event = ec_simulate(&g, EngineMode::EventDriven, &pol, max_t)
        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
    let tr_dt = ec_simulate(&g, EngineMode::FixedDt, &pol, max_t)
        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

    fn parse_kv_f64(lines: &[String], key: &str) -> Option<f64> {
        let prefix = format!("{key}=");
        for s in lines {
            if let Some(rest) = s.strip_prefix(&prefix) {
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

    let out = CompareOut { event: tr_event, fixed: tr_dt, dev_time, pass };
    let json = serde_json::to_string(&out)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(json)
}

#[cfg(feature = "extension-module")]
#[pymodule]
fn nir_python(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(load_cbor, m)?)?;
    m.add_function(wrap_pyfunction!(dump_cbor, m)?)?;
    m.add_function(wrap_pyfunction!(simulate, m)?)?;
    m.add_function(wrap_pyfunction!(compare, m)?)?;
    Ok(())
}

// When feature is not enabled, provide a no-op module to keep workspace buildable.
#[cfg(not(feature = "extension-module"))]
pub mod stub {
    // empty
}
