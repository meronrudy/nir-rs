# Determinism

- Containers: use BTreeMap/BTreeSet in public API
- Traversal: stable topological order using sorted frontiers
- Serialization: canonical CBOR (sorted keys, definite lengths, f64 only)
- Floats: no NaN comparisons in Eq/Ord; canonical encode NaN pattern if present
- Toolchain: pinned Rust toolchain; CI tests byte identity
- No timestamps/wall-clock in formats

See analysis: [NIR-main/DETERMINISM_FINDINGS_NIR.md](../NIR-main/DETERMINISM_FINDINGS_NIR.md:1)
