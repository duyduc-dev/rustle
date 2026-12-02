//! How maps and sets are copied.

use wasm_bindgen::{JsCast, JsValue};

use super::Copier;
use super::Log;
use crate::__rt::{Key, Map, Record, Set};

impl<K: Log + Key, V: Log + Clone + 'static> Log for Map<K, V> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let map = self.clone();
        let create = || js_sys::Map::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            // `create` made a map.
            let target: &js_sys::Map = target.unchecked_ref();
            for (key, value) in map.entries() {
                let key = key.copy(copier);
                target.set(&key, &value.copy(copier));
            }
        })
    }
}

impl<T: Log + Key> Log for Set<T> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let set = self.clone();
        let create = || js_sys::Set::new(&JsValue::UNDEFINED).into();
        copier.shared(self.address(), create, move |copier, target| {
            let target: &js_sys::Set = target.unchecked_ref();
            for item in set.iter() {
                target.add(&item.copy(copier));
            }
        })
    }
}

/// A record is printed as a plain object, whose keys JavaScript puts in order.
impl<V: Log + Clone + 'static> Log for Record<V> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let record = self.clone();
        let create = || js_sys::Object::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            for (key, value) in record.added() {
                let key = key.copy(copier);
                let value = value.copy(copier);
                // `Reflect.set` keeps the key as text, whatever it looks like.
                let _ = js_sys::Reflect::set(target, &key, &value);
            }
        })
    }
}
