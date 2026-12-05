//! The JavaScript next to the Wasm, and the browser functions it provides.

use wasm_bindgen::prelude::*;

// JavaScript that is shipped next to the Wasm.
#[wasm_bindgen(inline_js = r#"
// Which Wasm instance is running, and whether it has stopped. This is kept in
// JavaScript because it must survive when the instance is replaced.
let instance = 0;
let stopped = false;

export function __tsrs_started() { instance += 1; stopped = false; }
export function __tsrs_stopped() { stopped = true; }

export function __tsrs_listen(target, type, handler) {
  const born = instance;
  target.addEventListener(type, (event) => {
    // A listener made before a stop must not call into Wasm again: its data is
    // in memory that is damaged or gone.
    if (stopped || born !== instance) return;
    try {
      // Only a keyboard event has a key. Other listeners ignore what is passed.
      handler(event.key ?? "", event);
    } catch (error) {
      // A stop has already reported itself. Anything else, such as too many
      // nested calls, is reported here.
      if (!stopped) {
        stopped = true;
        console.error(`tsrs stopped: a ${type} listener did not finish: ${error}`);
      }
      throw error;
    }
  });
}

export function __tsrs_timer(handler, delay, repeats) {
  const born = instance;
  const run = () => {
    // As with listeners: a timer set before a stop must not call into Wasm.
    if (stopped || born !== instance) {
      if (repeats) clearInterval(id);
      return;
    }
    try {
      handler();
    } catch (error) {
      if (!stopped) {
        stopped = true;
        console.error(`tsrs stopped: a timer did not finish: ${error}`);
      }
      throw error;
    }
  };
  const id = repeats ? setInterval(run, delay) : setTimeout(run, delay);
  return id;
}
export function __tsrs_clear_timeout(id) { clearTimeout(id); }
export function __tsrs_clear_interval(id) { clearInterval(id); }
export function __tsrs_prevent_default(event) { event.preventDefault(); }
export function __tsrs_flag(event, name) { return event[name] === true; }
export function __tsrs_focus(node) { node.focus(); }
export function __tsrs_blur(node) { node.blur(); }

// A weak handle to an element, which does not keep it alive.
export function __tsrs_weak(node) { return new WeakRef(node); }
export function __tsrs_deref(weak) { return weak.deref(); }
// `target` holds `other` for as long as it lives, as the closure of its listener
// does. JavaScript can then see that they stay or go together.
export function __tsrs_keep(target, other) { (target.__tsrsKept ??= []).push(other); }

export function __tsrs_text(node) { return node.textContent; }
export function __tsrs_has_elements(node) { return node.firstElementChild !== null; }
export function __tsrs_set_text(node, text) { node.textContent = text; }
export function __tsrs_html(node) { return node.innerHTML; }
export function __tsrs_set_html(node, html) { node.innerHTML = html; }
export function __tsrs_insert_html(node, place, html) { node.insertAdjacentHTML(place, html); }
export function __tsrs_append(node, nodes) { node.append(...nodes); }
export function __tsrs_prepend(node, nodes) { node.prepend(...nodes); }
export function __tsrs_replace_children(node, nodes) { node.replaceChildren(...nodes); }
export function __tsrs_after(node, nodes) { node.after(...nodes); }
export function __tsrs_before(node, nodes) { node.before(...nodes); }
export function __tsrs_clone(node, deep) { return node.cloneNode(deep); }
export function __tsrs_remove(node) { node.remove(); }
export function __tsrs_attribute(node, name) { return node.getAttribute(name); }
export function __tsrs_set_attribute(node, name, value) { node.setAttribute(name, value); }
export function __tsrs_remove_attribute(node, name) { node.removeAttribute(name); }
export function __tsrs_value(node) { return node.value; }
export function __tsrs_set_value(node, value) { node.value = value; }
export function __tsrs_disabled(node) { return node.disabled === true; }
export function __tsrs_set_disabled(node, flag) { node.disabled = flag; }
export function __tsrs_hidden(node) { return node.hidden === true; }
export function __tsrs_set_hidden(node, flag) { node.hidden = flag; }
export function __tsrs_checked(node) { return node.checked; }
export function __tsrs_set_checked(node, checked) { node.checked = checked; }
"#)]
extern "C" {
    pub(super) fn __tsrs_started();
    pub(super) fn __tsrs_stopped();
    pub(super) fn __tsrs_listen(target: &web_sys::Element, kind: &str, handler: JsValue);
    pub(super) fn __tsrs_timer(handler: JsValue, delay: f64, repeats: bool) -> f64;
    pub(super) fn __tsrs_clear_timeout(id: f64);
    pub(super) fn __tsrs_clear_interval(id: f64);
    pub(super) fn __tsrs_weak(node: &web_sys::Element) -> JsValue;
    pub(super) fn __tsrs_deref(weak: &JsValue) -> JsValue;
    pub(super) fn __tsrs_keep(target: &web_sys::Element, other: &web_sys::Element);
    pub(super) fn __tsrs_prevent_default(event: &JsValue);
    pub(super) fn __tsrs_flag(event: &JsValue, name: &str) -> bool;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_focus(node: &web_sys::Element) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_blur(node: &web_sys::Element) -> Result<(), JsValue>;
    pub(super) fn __tsrs_text(node: &web_sys::Element) -> js_sys::JsString;
    pub(super) fn __tsrs_has_elements(node: &web_sys::Element) -> bool;
    // `catch` turns a JavaScript exception into an `Err`.
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_text(
        node: &web_sys::Element,
        text: js_sys::JsString,
    ) -> Result<(), JsValue>;
    pub(super) fn __tsrs_html(node: &web_sys::Element) -> js_sys::JsString;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_html(
        node: &web_sys::Element,
        html: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_insert_html(
        node: &web_sys::Element,
        place: js_sys::JsString,
        html: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_append(
        node: &web_sys::Element,
        nodes: &js_sys::Array,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_prepend(
        node: &web_sys::Element,
        nodes: &js_sys::Array,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_replace_children(
        node: &web_sys::Element,
        nodes: &js_sys::Array,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_after(
        node: &web_sys::Element,
        nodes: &js_sys::Array,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_before(
        node: &web_sys::Element,
        nodes: &js_sys::Array,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_clone(
        node: &web_sys::Element,
        deep: bool,
    ) -> Result<web_sys::Element, JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_remove(node: &web_sys::Element) -> Result<(), JsValue>;
    pub(super) fn __tsrs_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Option<js_sys::JsString>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_remove_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Result<(), JsValue>;
    pub(super) fn __tsrs_value(node: &web_sys::Element) -> js_sys::JsString;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_value(
        node: &web_sys::Element,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    pub(super) fn __tsrs_disabled(node: &web_sys::Element) -> bool;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_disabled(node: &web_sys::Element, flag: bool) -> Result<(), JsValue>;
    pub(super) fn __tsrs_hidden(node: &web_sys::Element) -> bool;
    #[wasm_bindgen(catch)]
    pub(super) fn __tsrs_set_hidden(node: &web_sys::Element, flag: bool) -> Result<(), JsValue>;
    pub(super) fn __tsrs_checked(node: &web_sys::Element) -> bool;
    pub(super) fn __tsrs_set_checked(node: &web_sys::Element, checked: bool);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    pub(super) fn console_error(message: &str);
}
