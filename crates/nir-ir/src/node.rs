use crate::{attrs::AttrValue, ids::{NodeId, PortId, TypeId}, types::Type};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Port {
    pub id: PortId,
    pub ty: TypeId,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub inputs: BTreeMap<PortId, Type>,
    #[serde(default)]
    pub outputs: BTreeMap<PortId, Type>,
    #[serde(default)]
    pub attrs: BTreeMap<String, AttrValue>,
}

impl Node {
    pub fn new(id: NodeId, kind: impl Into<String>) -> Self {
        Self { id, kind: kind.into(), inputs: BTreeMap::new(), outputs: BTreeMap::new(), attrs: BTreeMap::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{types::{DType, Shape, Type}};
    #[test]
    fn node_construct() {
        let mut n = Node::new("n0".parse().unwrap(), "Input");
        n.outputs.insert("out".parse().unwrap(), Type::Tensor { dtype: DType::F64, shape: Shape::new(vec![1, 2]) });
        assert_eq!(n.kind, "Input");
    }
}
