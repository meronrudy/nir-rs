#![forbid(unsafe_code)]
#![deny(warnings)]

#[cfg(feature = "extension-module")]
use pyo3::prelude::*;

#[cfg(feature = "extension-module")]
#[pyfunction]
fn load_cbor(path: &str) -> PyResult<String> {
    use std::fs;
    use nir_io::{Reader, cbor::CborFormat};
    let bytes = fs::read(path).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    let r = Reader::new(CborFormat, 1);
    let g = r.read(&bytes).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(format!("Graph(id={}, nodes={})", g.id, g.nodes.len()))
}

#[cfg(feature = "extension-module")]
#[pyfunction]
fn dump_cbor(path: &str) -> PyResult<()> {
    use std::fs;
    use nir_io::{Writer, cbor::CborFormat};
    use nir_ir::{Graph, GraphId, node::Node};
    let mut g = Graph::new(GraphId::new("demo"));
    g.nodes.insert("n".parse().unwrap(), Node::new("n".parse().unwrap(), "Input"));
    let w = Writer::new(CborFormat, 1);
    let bytes = w.write(&g).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    fs::write(path, bytes).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    Ok(())
}

#[cfg(feature = "extension-module")]
#[pymodule]
fn nir_python(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(load_cbor, m)?)?;
    m.add_function(wrap_pyfunction!(dump_cbor, m)?)?;
    Ok(())
}

// When feature is not enabled, provide a no-op module to keep workspace buildable.
#[cfg(not(feature = "extension-module"))]
pub mod stub {
    // empty
}
