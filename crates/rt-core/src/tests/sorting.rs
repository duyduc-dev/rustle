//! `sort` gives what V8 gives, also for a comparison that is not consistent.

use crate::*;

fn sorted(items: &[f64]) -> Vec<f64> {
    let array = Array::from_vec(items.to_vec());
    array.sort(|a: f64, b: f64| a - b);
    (0..array.length()).map(|i| array.at(i).unwrap()).collect()
}

/// `NaN` is not equal to itself: compare the bits.
fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

const NAN: f64 = f64::NAN;

#[test]
fn nan_in_the_comparison_orders_as_node_does() {
    // Each answer was printed by Node: `[3, NaN, 1, 2].sort((a, b) => a - b)`.
    for (items, node) in [
        (vec![3.0, NAN, 1.0, 2.0], vec![3.0, NAN, 1.0, 2.0]),
        (
            vec![5.0, 4.0, NAN, 3.0, 2.0, 1.0],
            vec![1.0, 2.0, 3.0, 4.0, 5.0, NAN],
        ),
    ] {
        let found = sorted(&items);
        assert!(same(&found, &node), "{items:?}: {found:?}, Node {node:?}");
    }
}

#[test]
fn a_consistent_comparison_sorts_and_is_stable() {
    let items: Vec<f64> = (0..500).map(|i| f64::from((i * 7919) % 101)).collect();
    let mut expected = items.clone();
    expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(same(&sorted(&items), &expected));
}
