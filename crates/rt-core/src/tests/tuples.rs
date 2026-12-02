//! Tuples: a fixed list of items of different types, shared like an array.

use super::s;
use crate::*;

#[test]
fn items_are_read_and_written_by_position() {
    let pair = Tuple::<(i32, Str)>::new(1, s("a"));
    assert_eq!(pair.get_0(), 1);
    assert!(pair.get_1() == s("a"));
    pair.set_0(7);
    pair.set_1(s("b"));
    assert_eq!(pair.get_0(), 7);
    assert!(pair.get_1() == s("b"));
}

#[test]
fn a_clone_is_another_handle_to_the_same_items() {
    let first = Tuple::<(f64, bool)>::new(1.5, false);
    let second = first.clone();
    second.set_1(true);
    assert!(first.get_1());
}

#[test]
fn three_and_four_items() {
    let three = Tuple::<(i32, i32, i32)>::new(1, 2, 3);
    three.set_2(9);
    assert_eq!(three.get_0() + three.get_1() + three.get_2(), 12);
    let four = Tuple::<(i32, i32, i32, i32)>::new(1, 2, 3, 4);
    four.set_3(0);
    assert_eq!(
        (four.get_0(), four.get_1(), four.get_2(), four.get_3()),
        (1, 2, 3, 0)
    );
}

#[test]
fn an_item_can_be_a_tuple_or_an_array() {
    let inner = Tuple::<(i32, i32)>::new(1, 2);
    let outer =
        Tuple::<(Tuple<(i32, i32)>, Array<i32>)>::new(inner.clone(), Array::from_vec(vec![5]));
    outer.get_0().set_1(8);
    assert_eq!(inner.get_1(), 8);
    outer.get_1().push(6);
    assert_eq!(outer.get_1().length(), 2);
}
