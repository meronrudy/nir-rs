use crate::{graph::Graph, ids::NodeId};

pub fn topo_order(g: &Graph) -> Vec<NodeId> {
    // Deterministic fallback: lexicographic node order (placeholder)
    let mut v: Vec<NodeId> = g.nodes.keys().cloned().collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{graph::Graph, node::Node};
    #[test]
    fn topo_is_stable() {
        let mut g = Graph::new("g".parse().unwrap());
        g.nodes.insert("b".parse().unwrap(), Node::new("b".parse().unwrap(), "X"));
        g.nodes.insert("a".parse().unwrap(), Node::new("a".parse().unwrap(), "X"));
        let o = topo_order(&g);
        assert_eq!(o.iter().map(|x| x.to_string()).collect::<Vec<_>>(), vec!["a","b"]);
    }
}
