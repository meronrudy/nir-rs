# Architecture

Overview
- Goal: a deterministic, portable Rust core for NIR with a stable IR, robust IO, and clean frontends (CLI and Python).
- Principles:
  - Deterministic traversal and validation over a purely data-oriented IR
  - Strict serialization discipline with versioned formats
  - Minimal, well-defined crate boundaries
  - No implicit global state; explicit context threading
  - Feature flags isolate optional legacy support

Crates
- nir-ir (data model; deterministic traversal and validation)
  - Source files: [nir-rs/crates/nir-ir/src/graph.rs](nir-rs/crates/nir-ir/src/graph.rs:1), [nir-rs/crates/nir-ir/src/node.rs](nir-rs/crates/nir-ir/src/node.rs:1), [nir-rs/crates/nir-ir/src/attrs.rs](nir-rs/crates/nir-ir/src/attrs.rs:1)
  - Responsibilities
    - Define the canonical, serde-friendly IR data structures
    - Provide construction helpers that do not allocate hidden state
    - Implement deterministic graph traversal with a stable ordering
    - Provide pure validation routines with reproducible results
  - Determinism
    - Use stable keys/indices and ordered maps where iteration order matters
    - Avoid clocks, random sources, and thread-dependent behavior in library code
  - Errors and testing
    - Structured errors (model/validation) with human- and machine-readable context
    - Determinism tests mirror Python-side tests such as [NIR-main/tests/test_determinism.py](NIR-main/tests/test_determinism.py:1)

- nir-io (formats; CBOR default, legacy HDF5 optional)
  - Source files: [nir-rs/crates/nir-io/src/format.rs](nir-rs/crates/nir-io/src/format.rs:1), [nir-rs/crates/nir-io/src/cbor.rs](nir-rs/crates/nir-io/src/cbor.rs:1), [nir-rs/crates/nir-io/src/legacy-hdf5.rs](nir-rs/crates/nir-io/src/legacy-hdf5.rs:1)
  - Responsibilities
    - Read/write versioned, portable on-disk formats for the IR
    - Enforce forward/backward compatibility constraints
    - Provide streaming-friendly APIs where practical
  - Formats
    - CBOR (default) -> .nirc
      - Deterministic encoding with canonical key order
      - File header with magic and semver
      - Round-trip safe for all stable fields from nir-ir
    - HDF5 legacy (read-only)
      - Behind the feature flag "legacy-hdf5"
      - Maps legacy NIR files to the current IR with best-effort fidelity
      - Not used for writing; new files use CBOR only
  - Versioning and schema evolution
    - Additive fields bump minor; breaking layout bumps major
    - Unknown safe fields ignored on read; write path emits only known fields
    - Each format module exposes its current on-disk version
  - Determinism
    - Canonical serializer config (sorted maps, fixed float encoding where applicable)
    - I/O occurs via explicit streams/paths; no global temp dirs
  - Errors and tests
    - Io-error types include path/format-kind context
    - Golden files for CBOR pin exact bytes across platforms
    - Legacy read samples guarded by cfg(feature = "legacy-hdf5")


- nir-cli (CLI front-end)
  - Manifest: [nir-rs/crates/nir-cli/Cargo.toml](nir-rs/crates/nir-cli/Cargo.toml:1)
  - Responsibilities
    - Validate, inspect, convert, and pretty-print IR files
    - Operate purely on files/streams; no global state
  - Typical subcommands
    - validate: load and validate a .nirc (CBOR) or legacy HDF5 (when enabled)
    - cat: print structural summaries; optional JSON/YAML output
    - convert: legacy HDF5 to CBOR
    - roundtrip-check: read -> write -> read and compare equivalence
  - UX principles
    - Machine-friendly by default (exit codes, stable output ordering)
    - No ANSI unless requested

- nir-python (Python bindings)
  - Responsibilities
    - Provide an ergonomic Python API layered over nir-ir, nir-io, and nir-ec
    - Offer NumPy-friendly views later by decoding JSON traces
  - Surface
    - simulate(path, mode, dt, eps_time, max_time) -> JSON Trace
    - compare(path, dt, eps_time, max_time) -> JSON { event, fixed, dev_time, pass }
    - Module: [nir-rs/crates/nir-python/src/lib.rs](nir-rs/crates/nir-python/src/lib.rs:1)
  - IO/parity
    - Uses CBOR v2 for read/write to maintain parity with CLI and ensure determinism
  - Design and packaging
    - pyo3/maturin-based bindings
    - Avoid implicit lossy conversions; preserve determinism across roundtrips
    - Wheels for common platforms; abi3 where feasible

Data flow
- Python API -> nir-ir Graph -> nir-io (cbor) -> .nirc
-                            \-> nir-io (legacy-hdf5, read-only) -> load legacy

Dependency boundaries
- nir-ir has no dependency on nir-io
- nir-io depends on nir-ir for data model types
- nir-cli depends on nir-io and nir-ir
- nir-python depends on nir-ir and nir-io
- The "legacy-hdf5" feature is defined in nir-io and opt-in for its consumers

Error handling and logging
- Library crates return typed errors; no panics for expected paths
- Errors are separated by concern: model/validation vs format/transport
- CLI maps errors to non-zero exit codes with machine-readable stderr
- Logging is opt-in; libraries do not require a global logger

Determinism and reproducibility
- Data structures avoid nondeterministic map iteration (use ordered maps or stable indices)
- Canonical CBOR serialization
- Version pinning in Cargo manifests where necessary for cross-platform stability
- Determinism references:
  - NIR findings: [NIR-main/DETERMINISM_FINDINGS_NIR.md](NIR-main/DETERMINISM_FINDINGS_NIR.md:1)
  - UEC findings: [uec copy/DETERMINISM_FINDINGS_UEC.md](uec copy/DETERMINISM_FINDINGS_UEC.md:1)

Schema evolution policy
- Additive changes: new optional fields default on read; writer elides default-equal fields
- Deprecations: reader remains tolerant; writer stops emitting after a grace period
- Breaking changes: major version bump; nir-cli convert provides migration

Examples
- Additive field example (reader tolerant, writer elides defaults):
  - Suppose Node gains an optional "debug_label: String" defaulting to "".
  - Reader behavior: if "debug_label" is absent, it is treated as "".
  - Writer behavior: if "debug_label" == "", it is omitted from output.
  - JSON illustration (conceptual):
    - Before:
      {
        "id": "n0",
        "kind": "Input"
      }
    - After (explicitly present but default):
      {
        "id": "n0",
        "kind": "Input",
        "debug_label": ""
      }
    - Writer output (elides default):
      {
        "id": "n0",
        "kind": "Input"
      }

- Backward-compat field guarding (minor bump):
  - nir-io parses unknown, safe fields by ignoring them on read.
  - Writers only emit fields known to this crate version to preserve older readers.

- Breaking change (major bump) with CLI migration:
  - If an attribute’s type changes incompatibly (e.g., i32 -> struct), bump the on-disk major version and expose a migrator in CLI convert:
    - nir-cli convert legacy.h5 model.nirc
    - nir-cli convert old-v1.nirc new-v2.nirc (future migration paths)
Testing strategy
- Unit tests per crate (validation, traversal order, I/O edges)
- Integration tests for read/write/roundtrip between crates
- Cross-language parity referencing Python tests under [NIR-main/tests/](NIR-main/tests/test_ir.py:1)
- Golden-byte fixtures for CBOR

Build and features
- Workspace manifest: [nir-rs/Cargo.toml](nir-rs/Cargo.toml:1)
- Default features: CBOR only
- Optional features:
  - legacy-hdf5 (read-only legacy import)
  - python (bindings build)
- CI policy: fmt, clippy, cargo-deny; MSRV documented in the workspace

Security and robustness
- No unsafe in public APIs; any unsafe blocks are audited and documented
- Input size and recursion guards for untrusted files
- Readers validate headers, versions, and bounds before allocation
- Unknown or experimental formats are rejected in release builds

CLI examples
- Validate a model:
  - nir-cli validate model.nirc
- Convert a legacy HDF5 file to CBOR:
  - nir-cli convert legacy.h5 model.nirc
- Print structure summary:
  - nir-cli cat model.nirc --summary

References
- Rewrite plan: [NIR-main/NIR_RUST_REWRITE_PLAN.md](NIR-main/NIR_RUST_REWRITE_PLAN.md:1)
- Determinism findings (NIR): [NIR-main/DETERMINISM_FINDINGS_NIR.md](NIR-main/DETERMINISM_FINDINGS_NIR.md:1)
- Determinism findings (UEC): [uec copy/DETERMINISM_FINDINGS_UEC.md](uec copy/DETERMINISM_FINDINGS_UEC.md:1)
