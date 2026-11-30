//! Arrays and their methods.

use super::s;
use crate::*;
use std::cell::Cell;

#[test]
fn arrays_are_shared() {
    let a = Array::from_vec(vec![1.0]);
    let b = a.clone();
    assert_eq!(b.push(2.0), 2);
    b.set(0, a.get(1));
    assert_eq!((a.length(), a.get(0), a.pop()), (2, 2.0, 2.0));
    assert_eq!(b.length(), 1);
}

#[test]
fn an_array_can_hold_itself_in_an_argument() {
    let a = Array::from_vec(vec![7]);
    a.push(a.get(0));
    a.set(0, a.get(0) + a.pop());
    assert_eq!((a.length(), a.get(0)), (1, 14));
}

#[test]
fn iteration_sees_items_added_during_the_loop() {
    let a = Array::from_vec(vec![1]);
    let mut seen = Vec::new();
    for x in a.iter() {
        seen.push(x);
        if x < 4 {
            a.push(x + 1);
        }
    }
    assert_eq!(seen, [1, 2, 3, 4]);
}

#[test]
fn removing_from_an_empty_array_is_allowed() {
    Array::<f64>::new().remove_last();
}

#[test]
#[should_panic(expected = "pop() on an empty array has no value")]
fn using_the_value_of_an_empty_pop_stops() {
    Array::<f64>::new().pop();
}

#[test]
#[should_panic(expected = "index 1 is out of range for length 1")]
fn writing_past_the_end_stops() {
    Array::from_vec(vec![1]).set(1, 2);
}

#[test]
fn integer_and_float_indexes_agree() {
    for index in [0, 1, 2] {
        assert_eq!(index.position(3), f64::from(index).position(3));
    }
}

#[test]
#[should_panic(expected = "index -1 is out of range for length 3")]
fn a_negative_integer_index_stops() {
    s("abc").get(-1);
}

#[test]
#[should_panic(expected = "index -2147483648 is out of range for length 0")]
fn the_smallest_integer_index_stops() {
    Array::<i32>::new().get(i32::MIN);
}

#[test]
fn array_methods_follow_js() {
    let a = Array::from_vec(vec![1, 2, 3, 4]);
    let doubled = a.map(|x, i| x * 2 + i);
    assert_eq!((doubled.get(0), doubled.get(3)), (2, 11));
    assert_eq!(a.filter(|x, _| x % 2 == 0).length(), 2);
    assert_eq!(a.reduce(|total, x, _| total * 10 + x, 0), 1234);
    assert!(a.some(|x, _| x == 3) && !a.some(|x, _| x > 4));
    assert!(a.every(|x, _| x > 0) && !a.every(|x, _| x > 1));
    assert_eq!(a.find_index(|x, _| x == 3), 2);
    assert_eq!(a.find_index(|x, _| x == 9), -1);
    let empty: Array<i32> = Array::new();
    assert!(empty.every(|_, _| false) && !empty.some(|_, _| true));
}

#[test]
fn items_added_during_a_method_are_not_visited() {
    let a = Array::from_vec(vec![1, 2]);
    let seen = a.map(|x, _| a.push(x));
    assert_eq!((seen.length(), a.length()), (2, 4));
}

#[test]
fn methods_cope_with_an_array_that_shrinks() {
    let a = Array::from_vec(vec![1, 2, 3, 4]);
    let visited = Cell::new(0);
    a.for_each(|_, _| {
        a.remove_last();
        visited.set(visited.get() + 1);
    });
    assert_eq!(visited.get(), 2);
}

#[test]
#[should_panic(expected = "the array was shortened during map()")]
fn map_stops_if_the_array_shrinks() {
    let a = Array::from_vec(vec![1, 2, 3]);
    a.map(|x, _| {
        a.remove_last();
        x
    });
}

#[test]
fn the_first_item_can_be_taken_and_given() {
    let a = Array::from_vec(vec![1, 2, 3]);
    assert_eq!(a.shift(), 1);
    assert_eq!(a.unshift(9), 3);
    assert_eq!((a.get(0), a.get(1), a.get(2)), (9, 2, 3));
    let empty = Array::<i32>::new();
    empty.remove_first();
    assert_eq!(empty.length(), 0);
}

#[test]
#[should_panic(expected = "shift() on an empty array has no value")]
fn shifting_an_empty_array_stops() {
    Array::<i32>::new().shift();
}

#[test]
fn splice_follows_javascript() {
    let numbers = || Array::from_vec(vec![0, 1, 2, 3, 4]);
    let list = |a: &Array<i32>| a.iter().collect::<Vec<_>>();
    let a = numbers();
    assert_eq!(list(&a.splice(1, 2, vec![7, 8, 9])), [1, 2]);
    assert_eq!(list(&a), [0, 7, 8, 9, 3, 4]);
    let a = numbers();
    assert_eq!(list(&a.splice(-2, f64::NAN, vec![])), []);
    assert_eq!(list(&a.splice(-2, 1.9, vec![])), [3]);
    assert_eq!(list(&a.splice_from(1)), [1, 2, 4]);
    assert_eq!(list(&a.splice(100, 100, vec![5])), []);
    assert_eq!(list(&a), [0, 5]);
}
