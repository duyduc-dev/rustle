//! Cycles in a graph of names.

use std::collections::{HashMap, HashSet};

/// For each name, the names it leads to directly.
pub(crate) type Graph = HashMap<String, HashSet<String>>;

/// The nodes that can reach themselves.
pub(crate) fn in_cycles(graph: &Graph) -> HashSet<String> {
    graph
        .keys()
        .filter(|start| reaches(graph, start, start))
        .cloned()
        .collect()
}

/// Is there a path of at least one step from `from` to `to`?
pub(crate) fn reaches(graph: &Graph, from: &str, to: &str) -> bool {
    let mut seen = HashSet::new();
    let mut pending = vec![from];
    while let Some(node) = pending.pop() {
        for next in graph.get(node).into_iter().flatten() {
            if next == to {
                return true;
            }
            if seen.insert(next.as_str()) {
                pending.push(next);
            }
        }
    }
    false
}
