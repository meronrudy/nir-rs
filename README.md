# nir-rs: Determinism-first NIR in Rust

Goals:
- Deterministic IR core and canonical IO across OS/architectures
- Backwards-compatibility for legacy HDF5 `.nir` (read-only)
- Canonical CBOR format (byte-identical, stable ordering)
- Python bindings via PyO3/maturin

Determinism guarantees:
- Stable data structures (BTreeMap/BTreeSet)
- Canonical serialization (sorted keys, definite lengths, f64 encoding)
- No timestamps; no wall-clock/time in on-disk format
- Build/toolchain pinned ([rust-toolchain.toml](rust-toolchain.toml))

Workspace layout:
- crates/nir-ir: Core IR types and deterministic traversal/validation stubs
- crates/nir-io: Canonical CBOR codec and legacy HDF5 reader (feature gated)
- crates/nir-cli: CLI tools (convert, validate, info)
- crates/nir-python: PyO3 bindings (optional feature)

Quick start:
- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- CLI: `cargo run -p nir-cli -- --help`

Determinism analysis and plan:
- Findings: [NIR-main/DETERMINISM_FINDINGS_NIR.md](NIR-main/DETERMINISM_FINDINGS_NIR.md:1)
- Plan: [NIR-main/NIR_RUST_REWRITE_PLAN.md](NIR-main/NIR_RUST_REWRITE_PLAN.md:1)

Local determinism check:
- Run `cargo test -p nir-io cbor_determinism -- --nocapture`

Contributing: see [CONTRIBUTING.md](CONTRIBUTING.md:1)
Security: see [SECURITY.md](SECURITY.md:1)
