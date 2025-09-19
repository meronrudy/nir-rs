use crate::{graph::Graph, ids::NodeId};

pub fn topo_order(g: &Graph) -> Vec<NodeId> {
    // Deterministic fallback: lexicographic node order (placeholder)
    let mut v: Vec<NodeId> = g.nodes.keys().cloned().collect();
    v.sort();
    v
}

/// Deterministic scheduling "view" for event-driven engines.
/// Policy:
/// - primary: topological-like (here lexicographic as placeholder)
/// - tie-breakers: node id lexicographic, then port id lexicographic when applicable
pub fn schedule_view_event_driven(g: &Graph) -> Vec<NodeId> {
    // For MVP, reuse topo_order which is deterministic
    topo_order(g)
}

/// Deterministic scheduling "view" for fixed-dt engines (grid-based).
/// Policy:
/// - order by node id deterministically (lexicographic)
/// - intended to be paired with an external time grid on the engine side
pub fn schedule_view_fixed_dt(g: &Graph) -> Vec<NodeId> {
    topo_order(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{graph::Graph, node::Node};
    #[test]
    fn topo_is_stable() {
        let mut g = Graph::new("g".parse().unwrap());
        g.nodes
            .insert("b".parse().unwrap(), Node::new("b".parse().unwrap(), "X"));
        g.nodes
            .insert("a".parse().unwrap(), Node::new("a".parse().unwrap(), "X"));
        let o = topo_order(&g);
        assert_eq!(
            o.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn schedule_views_are_deterministic() {
        let mut g = Graph::new("g".parse().unwrap());
        for id in ["n3", "n1", "n2"] {
            g.nodes
                .insert(id.parse().unwrap(), Node::new(id.parse().unwrap(), "X"));
        }
        let ev = schedule_view_event_driven(&g);
        let dt = schedule_view_fixed_dt(&g);
        let lex = topo_order(&g);

        let to_vec = |v: Vec<NodeId>| v.into_iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(to_vec(ev.clone()), to_vec(lex.clone()));
        assert_eq!(to_vec(dt.clone()), to_vec(lex.clone()));
        // Explicit order check: lexicographic
        assert_eq!(to_vec(lex), vec!["n1", "n2", "n3"]);
    }
}
