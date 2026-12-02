//! Calls into Wasm: which are under way, and what a stop does.

use super::__tsrs_started;
use super::__tsrs_stopped;
use super::console_error;
use super::flush;
use std::cell::Cell;
use wasm_bindgen::prelude::*;

// Values that exist once per thread. A Wasm module has a single thread, so these
// work like module-level variables in TS.
thread_local! {
    /// How many calls into Wasm are under way.
    pub(super) static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// True while a DOM operation runs that may call back into Wasm.
    pub(super) static CALLING_OUT: Cell<bool> = const { Cell::new(false) };
}

/// What `enter` found, so that `leave` can put it back.
pub struct Call {
    depth: u32,
    calling_out: bool,
}

/// Every call from JavaScript, an export or a click, starts with this and ends
/// with `leave`.
///
/// A call can be cut off without Rust knowing, for example by the JS engine's
/// limit on nested calls. It never reaches `leave`. A new call may only start
/// inside another one while that one waits for the DOM, so any other overlap
/// means the earlier call was cut off.
pub fn enter() -> Call {
    let mut depth = DEPTH.get();
    let calling_out = CALLING_OUT.replace(false);
    if depth > 0 && !calling_out {
        abandon();
        depth = 0;
    }
    DEPTH.with(|current| {
        current.set(depth + 1);
        // The compiler is not told that a call can be cut off, so nothing
        // obliges it to keep this write. `black_box` asks it to.
        std::hint::black_box(current);
    });
    Call { depth, calling_out }
}

pub fn leave(call: Call) {
    // A call that started inside this one did not finish.
    if DEPTH.get() != call.depth + 1 {
        abandon();
    }
    flush();
    DEPTH.set(call.depth);
    CALLING_OUT.set(call.calling_out);
    // A call from JavaScript has ended: a listener, a timer or an export. With
    // no call under way, nothing is half done, so objects that only refer to
    // each other can be freed.
    if call.depth == 0 {
        crate::__rt::collect_if_needed();
    }
}

/// A call was cut off: the memory it held is never freed and its work is half
/// done. Like a stop, this ends the page's listeners, and the next call from
/// JavaScript gets a fresh instance.
fn abandon() {
    __tsrs_stopped();
    console_error("tsrs stopped: an earlier call did not finish");
    wasm_bindgen::handler::schedule_reinit();
}

/// Runs when the module is loaded, and again each time it is replaced.
pub fn started() {
    __tsrs_started();
}

/// Runs when the program stops.
pub fn stopped() {
    __tsrs_stopped();
    // JS would already have made the last assignment to `textContent`.
    flush();
}

/// Runs a DOM operation that may call back into Wasm. An exception stops the
/// program, as an uncaught one would in JS.
#[track_caller]
pub(super) fn call_out<T>(operation: impl FnOnce() -> Result<T, JsValue>) -> T {
    let before = CALLING_OUT.replace(true);
    let result = operation();
    CALLING_OUT.set(before);
    match result {
        Ok(value) => value,
        Err(error) => panic!("{}", describe(&error)),
    }
}

pub(super) fn describe(error: &JsValue) -> String {
    match error.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.message()),
        None => format!("{error:?}"),
    }
}
