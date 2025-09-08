# Architecture

Crates:
- nir-ir: data model and deterministic traversal/validation stubs
- nir-io: formats (cbor [default], legacy-hdf5 [optional])
- nir-cli: CLI front-end
- nir-python: Python bindings

Data flow:
Python API -> nir-ir Graph -> nir-io (cbor) -> .nirc
                           \-> nir-io (hdf5_legacy, read-only) -> load legacy

See plan: [NIR-main/NIR_RUST_REWRITE_PLAN.md](../NIR-main/NIR_RUST_REWRITE_PLAN.md:1)
