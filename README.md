a NIR rewrite in Rust is a solid base to build a full toolchain—parsers, verifiers, optimizers, runtimes, and hardware backends

Determinism analysis and plan:
- Findings: [NIR-main/DETERMINISM_FINDINGS_NIR.md](NIR-main/DETERMINISM_FINDINGS_NIR.md:1)
- Plan: [NIR-main/NIR_RUST_REWRITE_PLAN.md](NIR-main/NIR_RUST_REWRITE_PLAN.md:1)

Local determinism check:
- Run `cargo test -p nir-io cbor_determinism -- --nocapture`

Contributing: see [CONTRIBUTING.md](CONTRIBUTING.md:1)
Security: see [SECURITY.md](SECURITY.md:1)
