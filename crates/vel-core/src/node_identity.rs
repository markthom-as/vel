use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use uuid::Uuid;

/// Durable origin identifier for node-authored records.
///
/// Vel accepts both generated UUID-style identities and configured stable node
/// names such as `vel-desktop`. Ordering and conflict code must treat the value
/// as an opaque stable string; it must not infer topology or authority from the
/// textual shape.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeIdentity(pub(crate) String);

impl NodeIdentity {
    pub fn new() -> Self {
        Self(Uuid::new_v4().hyphenated().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for NodeIdentity {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for NodeIdentity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for NodeIdentity {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for NodeIdentity {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl AsRef<str> for NodeIdentity {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::NodeIdentity;

    #[test]
    fn node_identity_round_trips_uuid_string() {
        let original = "123e4567-e89b-12d3-a456-426614174000".to_string();
        let value = NodeIdentity::from(original.clone());
        let encoded = serde_json::to_string(&value).expect("node identity should serialize");
        let decoded: NodeIdentity =
            serde_json::from_str(&encoded).expect("node identity should deserialize");

        assert_eq!(decoded.as_ref(), original);
    }

    #[test]
    fn node_identity_allows_configured_stable_node_names() {
        let value = NodeIdentity::from("vel-desktop-tailnet-ts-net");

        assert_eq!(value.as_str(), "vel-desktop-tailnet-ts-net");
        assert_eq!(value.to_string(), "vel-desktop-tailnet-ts-net");
    }

    #[test]
    fn node_identity_new_generates_uuid_like_identity() {
        let value = NodeIdentity::new();

        uuid::Uuid::parse_str(value.as_str()).expect("generated node identity should parse");
    }
}
