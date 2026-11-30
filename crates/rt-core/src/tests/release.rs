//! Fields, captured values and freeing long chains.

use super::s;
use crate::*;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn a_field_can_be_set_from_its_own_value() {
    let field = Field::new(s("a"));
    field.set(Str::concat(&[&field.get(), &field.get()]));
    assert_eq!(field.get(), s("aa"));
}

/// A link in a chain, counting how many have been freed.
struct Link {
    next: Field<Option<Rc<Link>>>,
    freed: Rc<Cell<u32>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.freed.set(self.freed.get() + 1);
        release(self.next.take());
    }
}

#[test]
fn a_very_long_chain_is_freed_completely() {
    // Test threads have small stacks: nested drops would overflow this one.
    let freed = Rc::new(Cell::new(0));
    let mut head = None;
    for _ in 0..1_000_000 {
        head = Some(Rc::new(Link {
            next: Field::new(head),
            freed: freed.clone(),
        }));
    }
    drop(head);
    assert_eq!(freed.get(), 1_000_000);
}

#[test]
fn long_chains_of_closures_are_freed() {
    let mut head: Rc<dyn Fn() -> i32> = Rc::new(|| 0);
    for _ in 0..200_000 {
        let previous = Captured::new(Rc::clone(&head));
        head = Rc::new(move || previous() + 1);
    }
    // A test thread has a small stack: nested drops would overflow it.
    drop(head);
}

#[test]
fn long_chains_through_a_union_are_freed() {
    #[derive(Clone)]
    enum List {
        Item(Rc<Chained<List>>),
        End,
    }
    let mut head = List::End;
    for _ in 0..200_000 {
        head = List::Item(Rc::new(Chained::new(head)));
    }
    // A test thread has a small stack: nested drops would overflow it.
    assert!(matches!(head, List::Item(_)));
    drop(head);
}

#[test]
fn a_chained_field_is_read_and_written() {
    let field = Chained::new(Str::new("a"));
    field.set(Str::new("b"));
    assert_eq!(field.get(), "b");
}

#[test]
fn a_captured_value_is_used_like_the_value() {
    let items = Captured::new(Array::from_vec(vec![1, 2]));
    items.push(3);
    let copy: Array<i32> = items.clone();
    assert_eq!(copy.length(), 3);
}
