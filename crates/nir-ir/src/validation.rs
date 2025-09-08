use crate::{graph::{Edge, Graph}, Error};
use std::collections::{BTreeMap, BTreeSet};

pub fn validate_acyclic(g: &Graph) -> Result<(), Error> {
    // Minimal deterministic cycle check using Kahn's algorithm
    let mut indeg: BTreeMap<_, i64> = g.nodes.keys().map(|k| (k.clone(), 0)).collect();
    for e in &g.edges {
        if let Some(v) = indeg.get_mut(&e.dst.0) { *v += 1; }
    }
    let mut q: BTreeSet<_> = indeg.iter().filter(|(_, &d)| d == 0).map(|(k, _)| k.clone()).collect();
    let mut visited = 0usize;
    let mut outgoing: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for e in &g.edges {
        outgoing.entry(e.src.0.clone()).or_default().push(e.dst.0.clone());
    }
    while let Some(n) = q.pop_first() {
        visited += 1;
        if let Some(vs) = outgoing.get(&n) {
            for v in vs {
                let d = indeg.get_mut(v).unwrap();
                *d -= 1;
                if *d == 0 { q.insert(v.clone()); }
            }
        }
    }
    if visited == indeg.len() { Ok(()) } else { Err(Error::Validation("cycle detected".into())) }
}
