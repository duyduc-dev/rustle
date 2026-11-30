//! Going through the entries of a `Map` in order.

use super::Key;
use super::table::Table;
use std::cell::RefCell;
use std::rc::Rc;

/// Visits entries as JS does: those added during the loop too, and not those
/// removed before it reaches them.
pub struct Walk<K: Key, V: Clone + 'static> {
    table: Rc<RefCell<Table<K, V>>>,
    next: usize,
}

impl<K: Key, V: Clone + 'static> Walk<K, V> {
    pub(crate) fn new(table: &Rc<RefCell<Table<K, V>>>) -> Walk<K, V> {
        table.borrow_mut().walkers += 1;
        Walk {
            table: Rc::clone(table),
            next: 0,
        }
    }
}

impl<K: Key, V: Clone + 'static> Iterator for Walk<K, V> {
    type Item = (K, V);

    // The table is borrowed only while the next entry is copied out.
    fn next(&mut self) -> Option<(K, V)> {
        let table = self.table.borrow();
        while let Some(entry) = table.entries.get(self.next) {
            self.next += 1;
            if let Some((key, value)) = entry {
                return Some((key.clone(), value.clone()));
            }
        }
        None
    }
}

// Runs when the loop is over, however it ends.
impl<K: Key, V: Clone + 'static> Drop for Walk<K, V> {
    fn drop(&mut self) {
        let mut table = self.table.borrow_mut();
        table.walkers -= 1;
        table.close_gaps();
    }
}
