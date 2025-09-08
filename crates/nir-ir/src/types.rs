use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum DType {
    F64,
    I64,
    U64,
    Bool,
    Bytes,
    Str,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Shape {
    pub dims: Vec<i64>,
}

impl Shape {
    pub fn new(dims: Vec<i64>) -> Self { Self { dims } }
    pub fn size(&self) -> i64 { self.dims.iter().product() }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Type {
    Scalar(DType),
    Tensor { dtype: DType, shape: Shape },
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_product() {
        let s = Shape::new(vec![2,3,4]);
        assert_eq!(s.size(), 24);
    }
}
