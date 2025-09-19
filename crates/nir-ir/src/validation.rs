use crate::{graph::Graph, Error};
use std::collections::{BTreeMap, BTreeSet};

pub fn validate_acyclic(g: &Graph) -> Result<(), Error> {
    // Minimal deterministic cycle check using Kahn's algorithm
    let mut indeg: BTreeMap<_, i64> = g.nodes.keys().map(|k| (k.clone(), 0)).collect();
    for e in &g.edges {
        if let Some(v) = indeg.get_mut(&e.dst.0) {
            *v += 1;
        }
    }
    let mut q: BTreeSet<_> = indeg
        .iter()
        .filter(|(_, &d)| d == 0)
        .map(|(k, _)| k.clone())
        .collect();
    let mut visited = 0usize;
    let mut outgoing: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for e in &g.edges {
        outgoing
            .entry(e.src.0.clone())
            .or_default()
            .push(e.dst.0.clone());
    }
    while let Some(n) = q.pop_first() {
        visited += 1;
        if let Some(vs) = outgoing.get(&n) {
            for v in vs {
                let d = indeg.get_mut(v).unwrap();
                *d -= 1;
                if *d == 0 {
                    q.insert(v.clone());
                }
            }
        }
    }
    if visited == indeg.len() {
        Ok(())
    } else {
        Err(Error::Validation("cycle detected".into()))
    }
}

/// Validate optional unit/engine metadata on the graph.
/// - tolerance.dt and tolerance.epsilon_time must be seconds
/// - engine_hint.dt_override, if present, must be seconds
pub fn validate_units(g: &Graph) -> Result<(), Error> {
    // TolerancePolicy
    if let Some(tol) = &g.tolerance {
        if !tol.dt.dim.is_seconds() {
            return Err(Error::Validation(
                "tolerance.dt must have seconds dimension".into(),
            ));
        }
        if !tol.epsilon_time.dim.is_seconds() {
            return Err(Error::Validation(
                "tolerance.epsilon_time must have seconds dimension".into(),
            ));
        }
        // epsilon_state is unitless placeholder in MVP; no check
    }

    // EngineHint
    if let Some(hint) = &g.engine_hint {
        if let Some(dt) = &hint.dt_override {
            if !dt.dim.is_seconds() {
                return Err(Error::Validation(
                    "engine_hint.dt_override must have seconds dimension".into(),
                ));
            }
        }
        // backend is free-form string for MVP
    }

    // unit_aliases: allow any mapping; no check in MVP
    Ok(())
}

/// Validate EC processes attached to nodes:
/// - name fields in rules must be non-empty
/// - future: verify unit consistency within rule expressions (placeholder)
pub fn validate_ec_processes(g: &Graph) -> Result<(), Error> {
    use std::collections::BTreeSet;
    for (_nid, node) in &g.nodes {
        if let Some(proc_) = &node.ec_process {
            // Node kind should match process.node_kind as a soft check (warn in future; error now for safety)
            if !proc_.node_kind.is_empty() && proc_.node_kind != node.kind {
                return Err(Error::Validation(format!(
                    "ec_process.node_kind '{}' mismatches node.kind '{}'",
                    proc_.node_kind, node.kind
                )));
            }

            // State var names non-empty and unique
            let mut names: BTreeSet<String> = BTreeSet::new();
            for sv in &proc_.state_vars {
                if sv.name.trim().is_empty() {
                    return Err(Error::Validation(
                        "ec_process contains a state var with empty name".into(),
                    ));
                }
                if !names.insert(sv.name.clone()) {
                    return Err(Error::Validation(format!(
                        "duplicate state var name '{}'",
                        sv.name
                    )));
                }
                // Dim is allowed to be unitless; no further checks here
            }

            // Rules non-empty names + expr checks (structural + dimensional)
            let sv_dims: BTreeMap<String, crate::ec::Dim> = proc_
                .state_vars
                .iter()
                .map(|sv| (sv.name.clone(), sv.dim))
                .collect();
            for r in &proc_.rules {
                if r.name.trim().is_empty() {
                    return Err(Error::Validation(
                        "ec_process contains a rule with empty name".into(),
                    ));
                }
                if let Some(expr) = &r.expr {
                    // First structural sanity
                    validate_expr_structure(expr)?;
                    // Then dimensional consistency when dims are known
                    validate_expr_dimensional(expr, &sv_dims)?;
                }
            }
        }
    }
    Ok(())
}

//// Structural validation of expressions (MVP).
//// Ensures names are non-empty and tree is well-formed.
fn validate_expr_structure(e: &crate::ec::Expr) -> Result<(), Error> {
    use crate::ec::Expr::*;
    match e {
        Const { q: _ } => Ok(()),
        Var { name } => {
            if name.trim().is_empty() {
                Err(Error::Validation("expr var name empty".into()))
            } else {
                Ok(())
            }
        }
        Add { lhs, rhs }
        | Sub { lhs, rhs }
        | Mul { lhs, rhs }
        | Div { lhs, rhs } => {
            validate_expr_structure(lhs)?;
            validate_expr_structure(rhs)?;
            Ok(())
        }
        Neg { inner } => validate_expr_structure(inner),
    }
}

/// Infer the dimension of an expression given state variable dims.
/// Returns Ok(Some(dim)) when resolvable, Ok(None) when unknown (e.g., free Var),
/// and Err when a dimensional inconsistency is detected (e.g., Add/Sub of mismatched dims).
fn infer_expr_dim(
    e: &crate::ec::Expr,
    syms: &BTreeMap<String, crate::ec::Dim>,
) -> Result<Option<crate::ec::Dim>, Error> {
    use crate::ec::Expr::*;
    match e {
        Const { q } => Ok(Some(q.dim)),
        Var { name } => Ok(syms.get(name).copied()),
        Add { lhs, rhs } | Sub { lhs, rhs } => {
            let ld = infer_expr_dim(lhs, syms)?;
            let rd = infer_expr_dim(rhs, syms)?;
            match (ld, rd) {
                (Some(a), Some(b)) => {
                    if a == b {
                        Ok(Some(a))
                    } else {
                        Err(Error::Validation("expr add/sub dimension mismatch".into()))
                    }
                }
                _ => Ok(None),
            }
        }
        Mul { lhs, rhs } => {
            let ld = infer_expr_dim(lhs, syms)?;
            let rd = infer_expr_dim(rhs, syms)?;
            match (ld, rd) {
                (Some(a), Some(b)) => Ok(Some(a + b)),
                _ => Ok(None),
            }
        }
        Div { lhs, rhs } => {
            let ld = infer_expr_dim(lhs, syms)?;
            let rd = infer_expr_dim(rhs, syms)?;
            match (ld, rd) {
                (Some(a), Some(b)) => Ok(Some(a - b)),
                _ => Ok(None),
            }
        }
        Neg { inner } => infer_expr_dim(inner, syms),
    }
}

/// Dimensional validation for expressions using process state variable dims.
/// Currently treats unknown variable dims as "unknown" and skips enforcing
/// homogeneity in that branch.
fn validate_expr_dimensional(
    e: &crate::ec::Expr,
    syms: &BTreeMap<String, crate::ec::Dim>,
) -> Result<(), Error> {
    // Only the error case matters; successful inference or unknown are allowed.
    let _ = infer_expr_dim(e, syms)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ec::{Process, Rule, StateVar}, node::Node, ids::NodeId};

    #[test]
    fn ec_process_rule_name_must_not_be_empty() {
        let mut g = Graph::new("g".parse().unwrap());
        let mut n = Node::new(NodeId::new("n0"), "KindA");
        n.ec_process = Some(Process {
            node_kind: "KindA".into(),
            state_vars: vec![],
            rules: vec![Rule { name: "".into(), detail: None, expr: None }],
        });
        g.nodes.insert(n.id.clone(), n);
        let err = validate_ec_processes(&g).unwrap_err();
        assert!(format!("{err}").contains("empty name"));
    }

    #[test]
    fn ec_process_node_kind_must_match_node_kind() {
        let mut g = Graph::new("g".parse().unwrap());
        let mut n = Node::new(NodeId::new("n0"), "KindA");
        n.ec_process = Some(Process {
            node_kind: "DifferentKind".into(),
            state_vars: vec![],
            rules: vec![Rule { name: "r".into(), detail: None, expr: None }],
        });
        g.nodes.insert(n.id.clone(), n);
        let err = validate_ec_processes(&g).unwrap_err();
        assert!(format!("{err}").contains("mismatches"));
    }

    #[test]
    fn ec_process_state_var_names_unique_and_non_empty() {
        let mut g = Graph::new("g".parse().unwrap());
        let mut n = Node::new(NodeId::new("n0"), "K");
        n.ec_process = Some(Process {
            node_kind: "K".into(),
            state_vars: vec![
                StateVar { name: "v".into(), dim: crate::ec::Dim::unitless() },
                StateVar { name: "v".into(), dim: crate::ec::Dim::unitless() },
            ],
            rules: vec![],
        });
        g.nodes.insert(n.id.clone(), n);
        let err = validate_ec_processes(&g).unwrap_err();
        assert!(format!("{err}").contains("duplicate state var"));
    }
}
