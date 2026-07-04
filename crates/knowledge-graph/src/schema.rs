use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use reliq_knowledge::{Provenance, Confidence};

macro_rules! define_string_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            pub fn new_v4() -> Self {
                Self(Uuid::new_v4().to_string())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_string())
            }
        }

        impl FromStr for $name {
            type Err = std::convert::Infallible;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(s.to_string()))
            }
        }
    };
}

define_string_id!(NodeId);
define_string_id!(EdgeId);
define_string_id!(GraphId);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: NodeId,
    pub labels: Vec<String>,
    pub properties: HashMap<String, serde_json::Value>,
    pub provenance: Provenance,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub edge_type: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub confidence: Confidence,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanonicalEntity {
    pub id: NodeId,
    pub canonical_name: String,
    pub description: Option<String>,
    pub properties: HashMap<String, serde_json::Value>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityAlias {
    pub alias: String,
    pub canonical_id: NodeId,
    pub confidence: Confidence,
    pub is_human_override: bool,
}

impl GraphNode {
    pub fn new(
        id: NodeId,
        labels: Vec<String>,
        properties: HashMap<String, serde_json::Value>,
        provenance: Provenance,
    ) -> Self {
        Self {
            id,
            labels,
            properties,
            provenance,
            version: 1,
        }
    }
}

impl GraphEdge {
    pub fn new(
        source: NodeId,
        target: NodeId,
        edge_type: String,
        properties: HashMap<String, serde_json::Value>,
        confidence: Confidence,
        provenance: Provenance,
    ) -> Self {
        let id_str = format!("{}_{}_{}", source.0, target.0, edge_type);
        Self {
            id: EdgeId::new(id_str),
            source,
            target,
            edge_type,
            properties,
            confidence,
            provenance,
        }
    }
}
