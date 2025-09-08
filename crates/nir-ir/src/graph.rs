use crate::{ids::{GraphId, NodeId, PortId}, node::Node};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Edge {
    pub src: (NodeId, PortId),
    pub dst: (NodeId, PortId),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Graph {
    pub id: GraphId,
    #[serde(default)]
    pub nodes: BTreeMap<NodeId, Node>,
    #[serde(default)]
    pub edges: Vec<Edge>,
    #[serde(default)]
    pub inputs: BTreeSet<PortId>,
    #[serde(default)]
    pub outputs: BTreeSet<PortId>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl Graph {
    pub fn new(id: GraphId) -> Self {
        Self { id, nodes: BTreeMap::new(), edges: Vec::new(), inputs: BTreeSet::new(), outputs: BTreeSet::new(), metadata: BTreeMap::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_add_node() {
        let mut g = Graph::new("g0".parse().unwrap());
        g.nodes.insert("n0".parse().unwrap(), Node::new("n0".parse().unwrap(), "Input"));
        assert!(g.nodes.contains_key(&"n0".parse().unwrap()));
    }
}
