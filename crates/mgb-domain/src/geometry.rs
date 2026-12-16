use std::collections::{HashMap, HashSet};
/// Local area and downstream relationship from MINI.gtp.
#[derive(Clone, Debug, PartialEq)]
pub struct MiniTopology {
    pub mini_id: i64,
    pub downstream: Option<i64>,
    pub area_km2: f64,
}

/// Validate IDs, positive local areas, references and acyclic downstream paths.
pub fn validate_mini_topology(topology: &[MiniTopology]) -> Result<(), String> {
    let mut nodes = HashMap::new();
    for node in topology {
        if node.mini_id <= 0
            || !node.area_km2.is_finite()
            || node.area_km2 <= 0.0
            || node.downstream.is_some_and(|id| id <= 0)
            || nodes.insert(node.mini_id, node.downstream).is_some()
        {
            return Err("invalid or duplicate MINI topology".into());
        }
    }
    if nodes.is_empty() {
        return Err("empty MINI topology".into());
    }
    let mut complete = HashSet::new();
    for node in topology {
        let mut seen = HashSet::new();
        let mut current = Some(node.mini_id);
        while let Some(id) = current {
            if complete.contains(&id) {
                break;
            }
            if !seen.insert(id) {
                return Err(format!("MINI cycle at {id}"));
            }
            current = *nodes
                .get(&id)
                .ok_or_else(|| format!("unknown downstream MINI {id}"))?;
        }
        complete.extend(seen);
    }
    Ok(())
}
