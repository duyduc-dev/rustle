//! The cycle collector frees objects that only refer to each other, and nothing
//! else.

use crate::*;
use std::rc::{Rc, Weak};

/// A tree node with a link to its parent: a cycle through `parent` and `children`.
struct Node {
    id: i32,
    parent: Field<Option<Rc<Node>>>,
    children: Field<Array<Rc<Node>>>,
    slot: Slot,
}

impl Trace for Node {
    fn trace(&self, visit: &mut dyn Visit) {
        self.parent.trace(visit);
        self.children.trace(visit);
    }
}

impl Collect for Node {
    fn slot(&self) -> &Slot {
        &self.slot
    }
    fn clear(&self) {
        self.parent.clear();
        self.children.clear();
    }
}

fn node(id: i32) -> Rc<Node> {
    register(Rc::new(Node {
        id,
        parent: Field::new(None),
        children: Field::new(Array::new()),
        slot: Slot::new(),
    }))
}

fn adopt(parent: &Rc<Node>, child: &Rc<Node>) {
    child.parent.set(Some(Rc::clone(parent)));
    parent.children.get().push(Rc::clone(child));
}

fn alive(weak: &Weak<Node>) -> bool {
    weak.strong_count() > 0
}

#[test]
fn a_cycle_nobody_holds_is_freed() {
    let (a, b) = (node(1), node(2));
    adopt(&a, &b);
    let (wa, wb) = (Rc::downgrade(&a), Rc::downgrade(&b));
    drop((a, b));
    // The counts never reach zero without the collector.
    assert!(alive(&wa) && alive(&wb));
    assert_eq!(collect(), 2);
    assert!(!alive(&wa) && !alive(&wb));
}

#[test]
fn an_object_that_refers_to_itself_is_freed() {
    let a = node(1);
    a.parent.set(Some(Rc::clone(&a)));
    let wa = Rc::downgrade(&a);
    drop(a);
    assert_eq!(collect(), 1);
    assert!(!alive(&wa));
}

#[test]
fn a_cycle_that_something_holds_stays_whole() {
    let (a, b, c) = (node(1), node(2), node(3));
    adopt(&a, &b);
    adopt(&b, &c);
    let wc = Rc::downgrade(&c);
    drop((b, c));
    // `a` is held from outside, so the whole tree is.
    assert_eq!(collect(), 0);
    assert!(alive(&wc));
    let child = a.children.get().get(0);
    assert_eq!(child.id, 2);
    assert_eq!(child.children.get().get(0).id, 3);
    assert_eq!(child.parent.get().unwrap().id, 1);
}

#[test]
fn an_object_held_only_by_a_closure_is_not_freed() {
    let (a, b) = (node(1), node(2));
    adopt(&a, &b);
    // A function value keeps `b` alive. The collector cannot look inside it.
    let keep: Rc<dyn Fn() -> i32> = {
        let b = Rc::clone(&b);
        Rc::new(move || b.id)
    };
    let wa = Rc::downgrade(&a);
    drop((a, b));
    assert_eq!(collect(), 0);
    assert!(alive(&wa));
    assert_eq!(keep(), 2);
    // Neither was cleared.
    let b = node(0);
    drop(b);
}

#[test]
fn what_an_array_held_from_outside_reaches_stays() {
    let (a, b) = (node(1), node(2));
    adopt(&a, &b);
    // `a.children` is also held by this handle, and `b` points back to `a`.
    let shared = a.children.get();
    let (wa, wb) = (Rc::downgrade(&a), Rc::downgrade(&b));
    drop((a, b));
    assert_eq!(collect(), 0);
    assert!(alive(&wa) && alive(&wb));
    assert_eq!(shared.get(0).parent.get().unwrap().id, 1);
}

#[test]
fn an_array_held_from_outside_is_not_cleared_with_its_owner() {
    // `a` and `d` form a cycle that nobody holds, but `a` holds an array that
    // something else holds too, with an object in it that does not refer back.
    let (a, d, b) = (node(1), node(2), node(3));
    a.parent.set(Some(Rc::clone(&d)));
    d.parent.set(Some(Rc::clone(&a)));
    a.children.get().push(Rc::clone(&b));
    let shared = a.children.get();
    let (wa, wd, wb) = (Rc::downgrade(&a), Rc::downgrade(&d), Rc::downgrade(&b));
    drop((a, d, b));
    assert_eq!(collect(), 2);
    assert!(!alive(&wa) && !alive(&wd));
    // The array and what is in it were not touched.
    assert!(alive(&wb));
    assert_eq!(shared.length(), 1);
    assert_eq!(shared.get(0).id, 3);
}

#[test]
fn garbage_and_live_trees_are_told_apart() {
    let (keep, gone) = (node(1), node(2));
    for id in 10..20 {
        adopt(&keep, &node(id));
        adopt(&gone, &node(id + 100));
    }
    let wgone = Rc::downgrade(&gone);
    drop(gone);
    assert_eq!(collect(), 11);
    assert!(!alive(&wgone));
    assert_eq!(keep.children.get().length(), 10);
    assert_eq!(keep.children.get().get(9).parent.get().unwrap().id, 1);
}

#[test]
fn a_long_ring_is_freed_without_a_deep_stack() {
    let first = node(0);
    let mut last = Rc::clone(&first);
    for id in 1..200_000 {
        let next = node(id);
        adopt(&last, &next);
        last = next;
    }
    // The ring closes.
    adopt(&last, &first);
    drop((first, last));
    assert_eq!(collect(), 200_000);
}

#[test]
fn dead_entries_leave_the_registry() {
    for id in 0..1000 {
        drop(node(id));
    }
    // An object that is freed takes its entry away at once: nothing is left to
    // clean, and the memory can be used again.
    assert_eq!(registered(), 0);
}

#[test]
fn a_freed_objects_place_in_the_registry_is_used_again() {
    // Making and freeing one object at a time never grows the registry.
    for id in 0..10 {
        drop(node(id));
    }
    assert_eq!(registry_size(), 1);
    let (a, b) = (node(1), node(2));
    drop(a);
    let c = node(3);
    assert_eq!(registry_size(), 2);
    assert_eq!(registered(), 2);
    drop((b, c));
}

#[test]
fn a_collection_packs_the_registry() {
    // Every tenth object stays; the others leave gaps, and a pair that refers to
    // itself is garbage.
    let all: Vec<_> = (0..1000).map(node).collect();
    let kept: Vec<_> = all
        .into_iter()
        .enumerate()
        .filter_map(|(at, object)| (at % 10 == 0).then_some(object))
        .collect();
    let (a, b) = (node(-1), node(-2));
    adopt(&a, &b);
    drop((a, b));
    assert!(registry_size() >= 1000);
    assert_eq!(collect(), 2);
    assert_eq!(registered(), 100);
    assert_eq!(registry_size(), 100);
    // The objects that stay still find their place when they are freed.
    drop(kept);
    assert_eq!(registered(), 0);
}

#[test]
fn what_a_collection_frees_leaves_the_registry_too() {
    let (a, b) = (node(1), node(2));
    adopt(&a, &b);
    let keeper = node(3);
    drop((a, b));
    assert_eq!(registered(), 3);
    assert_eq!(collect(), 2);
    assert_eq!(registered(), 1);
    drop(keeper);
    assert_eq!(registered(), 0);
}

#[test]
fn a_map_can_be_part_of_a_cycle() {
    struct Holder {
        by_name: Field<Map<Str, Rc<Holder>>>,
        slot: Slot,
    }
    impl Trace for Holder {
        fn trace(&self, visit: &mut dyn Visit) {
            self.by_name.trace(visit);
        }
    }
    impl Collect for Holder {
        fn slot(&self) -> &Slot {
            &self.slot
        }
        fn clear(&self) {
            self.by_name.clear();
        }
    }
    let make = || {
        register(Rc::new(Holder {
            by_name: Field::new(Map::new()),
            slot: Slot::new(),
        }))
    };
    let (a, b) = (make(), make());
    a.by_name.get().set(Str::new("b"), Rc::clone(&b));
    b.by_name.get().set(Str::new("a"), Rc::clone(&a));
    let wa = Rc::downgrade(&a);
    drop((a, b));
    assert_eq!(collect(), 2);
    assert_eq!(wa.strong_count(), 0);
}
