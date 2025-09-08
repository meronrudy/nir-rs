# Canonical Format

Header: "NIRCBOR\\x01"
- Maps: sorted keys
- Arrays: definite length
- Floats: encode as f64; future work: RFC 8949 minimal float canonicalization
- Binary numeric blobs: little-endian
- Forbid indefinite-length encodings

Constraints:
- Disallow duplicate keys
- If NaN required, use a single quiet-NaN bit pattern (documented here)

Versioning:
- Include schema version; reject unknown major versions
