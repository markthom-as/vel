use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

use crate::NodeIdentity;

/// Comparable origin stamp for deterministic distributed updates.
///
/// The ordering contract is intentionally small: compare physical timestamp,
/// then per-node logical counter, then opaque node identity as the final stable
/// tie-breaker. It is not a full reconciliation policy by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderingStamp {
    pub physical_ts: i64,
    pub logical_counter: u32,
    pub node_id: NodeIdentity,
}

impl OrderingStamp {
    pub fn new(physical_ts: i64, logical_counter: u32, node_id: NodeIdentity) -> Self {
        Self {
            physical_ts,
            logical_counter,
            node_id,
        }
    }
}

impl PartialOrd for OrderingStamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrderingStamp {
    fn cmp(&self, other: &Self) -> Ordering {
        self.physical_ts
            .cmp(&other.physical_ts)
            .then_with(|| self.logical_counter.cmp(&other.logical_counter))
            .then_with(|| self.node_id.cmp(&other.node_id))
    }
}

#[cfg(test)]
mod tests {
    use super::OrderingStamp;
    use crate::NodeIdentity;

    #[test]
    fn ordering_stamp_orders_by_physical_time_first() {
        let earlier = OrderingStamp::new(1_710_000_000, 99, NodeIdentity::from("node-z"));
        let later = OrderingStamp::new(1_710_000_001, 0, NodeIdentity::from("node-a"));
        let mut values = vec![later.clone(), earlier.clone()];

        values.sort();

        assert_eq!(values, vec![earlier, later]);
    }

    #[test]
    fn ordering_stamp_orders_by_logical_counter_after_physical_time() {
        let earlier = OrderingStamp::new(1_710_000_000, 3, NodeIdentity::from("node-z"));
        let later = OrderingStamp::new(1_710_000_000, 4, NodeIdentity::from("node-a"));
        let mut values = vec![later.clone(), earlier.clone()];

        values.sort();

        assert_eq!(values, vec![earlier, later]);
    }

    #[test]
    fn ordering_stamp_sorts_deterministically_on_node_tiebreak() {
        let later = OrderingStamp::new(1_710_000_000, 4, NodeIdentity::from("node-b"));
        let earlier = OrderingStamp::new(1_710_000_000, 4, NodeIdentity::from("node-a"));
        let mut values = vec![later.clone(), earlier.clone()];

        values.sort();

        assert_eq!(values, vec![earlier, later]);
    }
}
