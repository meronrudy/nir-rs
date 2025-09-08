#![forbid(unsafe_code)]
#![deny(warnings)]

pub mod error;
pub mod ids;
pub mod types;
pub mod attrs;
pub mod node;
pub mod graph;
pub mod validation;
pub mod traversal;

pub use crate::error::Error;
pub use crate::graph::Graph;
pub use crate::ids::{GraphId, NodeId, PortId, TypeId};
pub use crate::node::{Node, Port};
pub use crate::types::{DType, Type, Shape};
pub use crate::attrs::AttrValue;
