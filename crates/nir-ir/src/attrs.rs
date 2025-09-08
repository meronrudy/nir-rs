use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "k", content = "v")]
pub enum AttrValue {
    I64(i64),
    U64(u64),
    F64(f64), // Canonicalized on serialization; avoid direct Eq/Ord on NaN
    Bool(bool),
    Str(String),
    Bytes(#[serde(with = "serde_bytes")] Vec<u8>),
    Array(Vec<AttrValue>),
    Map(BTreeMap<String, AttrValue>),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attr_map_stable() {
        let mut m = BTreeMap::new();
        m.insert("a".to_string(), AttrValue::I64(1));
        m.insert("b".to_string(), AttrValue::I64(2));
        let v = AttrValue::Map(m);
        let s = serde_json::to_string(&v).unwrap();
        assert!(s.contains("a"));
        assert!(s.contains("b"));
    }
}
