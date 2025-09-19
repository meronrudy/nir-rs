use crate::{
    ids::{GraphId, NodeId, PortId},
    node::Node,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub src: (NodeId, PortId),
    pub dst: (NodeId, PortId),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub id: GraphId,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub nodes: BTreeMap<NodeId, Node>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<Edge>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub inputs: BTreeSet<PortId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub outputs: BTreeSet<PortId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,

    // Unitful Event Calculus (UEC) related optional fields
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<crate::ec::TolerancePolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_hint: Option<crate::ec::EngineHint>,
    /// Optional registry of unit aliases used in this graph.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unit_aliases: BTreeMap<String, crate::ec::Dim>,
}

impl Graph {
    pub fn new(id: GraphId) -> Self {
        Self {
            id,
            nodes: BTreeMap::new(),
            edges: Vec::new(),
            inputs: BTreeSet::new(),
            outputs: BTreeSet::new(),
            metadata: BTreeMap::new(),
            tolerance: None,
            engine_hint: None,
            unit_aliases: BTreeMap::new(),
        }
    }
}
impl Graph {
    /// Deterministic topological-like order. Falls back to lexicographic ID order.
    /// See crate::traversal::topo_order for the concrete policy.
    pub fn topo_order(&self) -> Vec<crate::ids::NodeId> {
        crate::traversal::topo_order(self)
    }

    /// Visit nodes in a deterministic pre-order (currently aligned with topo_order).
    pub fn visit_preorder<F: FnMut(&crate::ids::NodeId)>(&self, mut f: F) {
        for nid in crate::traversal::topo_order(self) {
            f(&nid);
        }
    }

    /// Validate structural and unit invariants of the graph.
    pub fn validate(&self) -> Result<(), crate::error::Error> {
        // 1) Structural
        crate::validation::validate_acyclic(self)?;
        // 2) Units/EC-specific optional metadata checks
        crate::validation::validate_units(self)?;
        // 3) EC process well-formedness
        crate::validation::validate_ec_processes(self)?;
        Ok(())
    }
}

/// Unit alias and normalization helpers.
impl Graph {
    /// Insert or update a unit alias mapping.
    /// Returns the previous Dim if one was present.
    pub fn add_unit_alias(
        &mut self,
        name: impl Into<String>,
        dim: crate::ec::Dim,
    ) -> Option<crate::ec::Dim> {
        self.unit_aliases.insert(name.into(), dim)
    }

    /// Lookup a unit alias by name.
    pub fn unit_alias(&self, name: &str) -> Option<&crate::ec::Dim> {
        self.unit_aliases.get(name)
    }

    /// Normalize a unitful quantity to base SI by folding decimal scale (10^scale10) into the value
    /// and zeroing the scale exponent in the Dim.
    /// Example: 5 ms (scale10 = -3 on seconds) -> 0.005 s with scale10 = 0.
    pub fn normalize_quantity_to_base_si(
        &self,
        q: crate::ec::QuantityF64,
    ) -> crate::ec::QuantityF64 {
        let s = q.dim.scale10 as i32;
        if s == 0 {
            return q;
        }
        let factor = 10f64.powi(s);
        crate::ec::QuantityF64 {
            value: q.value * factor,
            dim: crate::ec::Dim {
                scale10: 0,
                ..q.dim
            },
        }
    }

    /// Convenience helper: true if this quantity is in seconds (no prefix).
    pub fn is_seconds_quantity(&self, q: &crate::ec::QuantityF64) -> bool {
        q.dim.is_seconds()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_add_node() {
        let mut g = Graph::new("g0".parse().unwrap());
        g.nodes.insert(
            "n0".parse().unwrap(),
            Node::new("n0".parse().unwrap(), "Input"),
        );
        assert!(g.nodes.contains_key(&"n0".parse().unwrap()));
    }
}
