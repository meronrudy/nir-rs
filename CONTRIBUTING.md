# Contributing to nir-rs

- Use Rust 1.78.0 (see [rust-toolchain.toml](rust-toolchain.toml:1))
- Run fmt/clippy: `cargo fmt --all` and `cargo clippy --workspace -D warnings`
- Determinism: use BTreeMap/BTreeSet in public types; avoid HashMap/HashSet
- Document encoding changes in [docs/format.md](docs/format.md:1)
- Logical commits with clear messages:
  - scaffold: create workspace and docs
  - feat(nir-ir): core IR types and deterministic collections
  - feat(nir-io): CBOR codec scaffolding and tests
  - feat(nir-cli): basic CLI
  - feat(nir-python): pyo3 scaffolding and round-trip test
  - chore: CI, cargo-deny
  - docs: architecture, determinism, format
