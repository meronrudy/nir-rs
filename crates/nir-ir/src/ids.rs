use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

macro_rules! id_newtype {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        pub struct $name(String);

        impl $name {
            pub fn new<S: Into<String>>(s: S) -> Self {
                Self(s.into())
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = crate::Error;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                if s.is_empty() {
                    return Err(crate::Error::InvalidId(stringify!($name).to_string()));
                }
                Ok(Self(s.to_string()))
            }
        }
    };
}

id_newtype!(GraphId);
id_newtype!(NodeId);
id_newtype!(PortId);
id_newtype!(TypeId);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_roundtrip() {
        let n: NodeId = "node_a".parse().unwrap();
        assert_eq!(n.to_string(), "node_a");
    }
}
