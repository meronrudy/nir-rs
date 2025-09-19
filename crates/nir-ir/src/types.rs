use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum DType {
    F64,
    I64,
    U64,
    Bool,
    Bytes,
    Str,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Shape {
    pub dims: Vec<i64>,
}

impl Shape {
    pub fn new(dims: Vec<i64>) -> Self {
        Self { dims }
    }
    pub fn size(&self) -> i64 {
        self.dims.iter().product()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Type {
    Scalar(DType),
    Tensor { dtype: DType, shape: Shape },
}

/// Minimal SI registry for unit dimensions (Dim lives in ec.rs).
/// This is a small helper to offer canonical names for common units and their dimensions.
/// Names are lowercase and intended for human-friendly aliasing in Graph::unit_aliases.
pub mod units {
    use crate::ec::Dim;
    use std::collections::BTreeMap;

    /// Build a canonical SI registry mapping string names to Dim.
    /// Includes base units and a small set of derived units commonly used for EC models.
    pub fn si_registry() -> BTreeMap<&'static str, Dim> {
        let mut m = BTreeMap::new();
        // base
        m.insert("s", Dim::seconds());
        m.insert("second", Dim::seconds());
        m.insert("ampere", Dim::amperes());
        m.insert("a", Dim::amperes());
        // derived (examples; extend as needed)
        m.insert("v", Dim::volts());
        m.insert("volt", Dim::volts());
        // unitless
        m.insert("1", Dim::unitless());
        m
    }

    /// Parse a unit name via the registry. Returns None if not found.
    pub fn parse(name: &str) -> Option<Dim> {
        let key = name.trim().to_ascii_lowercase();
        si_registry().get(key.as_str()).copied()
    }

    /// Convenience: returns true if the given textual unit represents seconds (no prefix).
    pub fn is_seconds_name(name: &str) -> bool {
        parse(name).map(|d| d.is_seconds()).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_product() {
        let s = Shape::new(vec![2, 3, 4]);
        assert_eq!(s.size(), 24);
    }

    #[test]
    fn si_registry_has_basic_units() {
        let m = units::si_registry();
        assert!(m.get("s").is_some());
        assert!(m.get("a").is_some());
        assert!(m.get("v").is_some());
        assert!(m.get("1").is_some());
    }

    #[test]
    fn parse_seconds_and_volts() {
        let s = units::parse("second").unwrap();
        assert!(s.is_seconds());
        let v = units::parse("Volt").unwrap();
        assert_eq!(v, crate::ec::Dim::volts());
    }

    #[test]
    fn is_seconds_name_helper() {
        assert!(units::is_seconds_name("s"));
        assert!(units::is_seconds_name("SECOND"));
        assert!(!units::is_seconds_name("a")); // ampere is not seconds
    }
}
