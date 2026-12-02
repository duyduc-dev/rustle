//! The collection itself: see `gc`.

use super::gc::{Collect, Edge, Trace, Visit, restore_registry, take_registry};
use super::hash::QuickHash;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What the passes know. An object is `held[i]`, and `index` says where.
struct Graph {
    index: HashMap<usize, usize, QuickHash>,
    /// How many references to each thing come from outside what the collector
    /// has seen, after subtracting those it has.
    outside: HashMap<usize, isize, QuickHash>,
    /// Objects found to be in use, and things such as arrays that were walked.
    live: HashSet<usize, QuickHash>,
    walked: HashSet<usize, QuickHash>,
    /// Objects found to be in use whose fields have not been walked yet.
    work: Vec<usize>,
}

/// Pass 1: takes away the references that come from objects.
struct Subtract<'a>(&'a mut Graph);

impl Visit for Subtract<'_> {
    fn edge(&mut self, edge: Edge<'_>) {
        if let Some(count) = self.0.outside.get_mut(&edge.key) {
            *count -= 1;
            return;
        }
        // An array or a map, met for the first time: this reference is one.
        self.0.outside.insert(edge.key, edge.strong as isize - 1);
        edge.node.trace(self);
    }
}

/// Pass 2: marks what an object in use can reach.
struct Mark<'a>(&'a mut Graph);

impl Visit for Mark<'_> {
    fn edge(&mut self, edge: Edge<'_>) {
        let graph = &mut *self.0;
        if let Some(&at) = graph.index.get(&edge.key) {
            if graph.live.insert(edge.key) {
                graph.work.push(at);
            }
        } else if graph.walked.insert(edge.key) {
            edge.node.trace(self);
        }
    }
}

/// Pass 2 also looks inside the arrays and maps that something outside holds,
/// even if the object that holds them is not in use.
struct Find<'a>(&'a mut Graph, HashSet<usize, QuickHash>);

impl Visit for Find<'_> {
    fn edge(&mut self, edge: Edge<'_>) {
        if self.0.index.contains_key(&edge.key) {
            return;
        }
        if self.0.outside.get(&edge.key).copied().unwrap_or(0) > 0 {
            Mark(self.0).edge(edge);
        } else if self.1.insert(edge.key) {
            edge.node.trace(self);
        }
    }
}

/// Frees the objects that only refer to each other. Gives how many.
pub fn collect() -> usize {
    let held: Vec<Rc<dyn Collect>> = take_registry()
        .iter()
        .filter_map(|weak| weak.upgrade())
        .collect();
    let key = |object: &Rc<dyn Collect>| Rc::as_ptr(object) as *const u8 as usize;
    let mut graph = Graph {
        index: held
            .iter()
            .enumerate()
            .map(|(at, o)| (key(o), at))
            .collect(),
        // This function holds one reference to each, which is not the program's.
        outside: held
            .iter()
            .map(|object| (key(object), Rc::strong_count(object) as isize - 1))
            .collect(),
        live: HashSet::default(),
        walked: HashSet::default(),
        work: Vec::new(),
    };
    for object in &held {
        object.trace(&mut Subtract(&mut graph));
    }
    // Whatever something outside holds is in use, and what it reaches.
    for (at, object) in held.iter().enumerate() {
        if graph.outside[&key(object)] > 0 && graph.live.insert(key(object)) {
            graph.work.push(at);
        }
    }
    let mut find = Find(&mut graph, HashSet::default());
    for object in &held {
        object.trace(&mut find);
    }
    while let Some(at) = graph.work.pop() {
        held[at].trace(&mut Mark(&mut graph));
    }
    let (alive, garbage): (Vec<_>, Vec<_>) = held
        .into_iter()
        .partition(|object| graph.live.contains(&key(object)));
    // Letting go of the fields leaves no reference between them, and the
    // objects are freed when these lists are.
    for object in &garbage {
        object.clear();
    }
    let freed = garbage.len();
    restore_registry(alive.iter().map(Rc::downgrade).collect());
    drop(garbage);
    freed
}
