#![forbid(unsafe_code)]
#![deny(warnings)]

pub mod attrs;
pub mod error;
pub mod graph;
pub mod ids;
pub mod node;
pub mod traversal;
pub mod types;
pub mod validation;
pub mod ec;

pub use crate::attrs::AttrValue;
pub use crate::error::Error;
pub use crate::graph::Graph;
pub use crate::ids::{GraphId, NodeId, PortId, TypeId};
pub use crate::node::{Node, Port};
pub use crate::types::{DType, Shape, Type};
pub use crate::ec::{
    Dim, EngineHint, EngineMode, EventKind, Process, QuantityF64, Rule, TolerancePolicy,
};
