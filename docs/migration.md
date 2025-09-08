# Migration from HDF5 `.nir`

- Read legacy via nir-io hdf5_legacy (feature gated)
- Map datasets/attrs to nir-ir Graph
- Known limitations: dtype normalization, metadata coercions
