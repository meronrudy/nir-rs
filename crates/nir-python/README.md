# nir-python

Minimal Python bindings for nir-rs via PyO3/maturin.

Install for development:
- `pip install maturin`
- `maturin develop -m crates/nir-python/Cargo.toml --features extension-module`

Usage:
```python
from nir_python import load_cbor, dump_cbor
g = {"id": "demo"}  # placeholder, real Graph exposed later
```
