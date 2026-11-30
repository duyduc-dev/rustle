//! `setTimeout` and `setInterval`.

use super::__tsrs_clear_interval;
use super::__tsrs_clear_timeout;
use super::__tsrs_timer;
use super::enter;
use super::leave;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

/// `setTimeout(callback, delay)`
pub fn set_timeout(callback: Rc<dyn Fn()>, delay: impl Into<f64>) -> f64 {
    start(callback, delay.into(), false)
}

/// `setInterval(callback, delay)`
pub fn set_interval(callback: Rc<dyn Fn()>, delay: impl Into<f64>) -> f64 {
    start(callback, delay.into(), true)
}

/// `clearTimeout(id)`
pub fn clear_timeout(id: impl Into<f64>) {
    __tsrs_clear_timeout(id.into());
}

/// `clearInterval(id)`
pub fn clear_interval(id: impl Into<f64>) {
    __tsrs_clear_interval(id.into());
}

fn start(callback: Rc<dyn Fn()>, delay: f64, repeats: bool) -> f64 {
    // As for a listener, JavaScript frees the closure once it lets go of it.
    let handler = Closure::<dyn Fn()>::new(move || {
        let call = enter();
        callback();
        leave(call);
    });
    __tsrs_timer(handler.into_js_value(), delay, repeats)
}
