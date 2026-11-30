//! Finding elements, the calls on `classList` and `style`, and timers.

use crate::generator::Generator;
use tsrs_checker::typed::{DomOp, Expr, Type};

impl Generator {
    pub(crate) fn query_text(&mut self, input: bool, all: bool, args: &[Expr]) -> String {
        let name = match (input, all) {
            (false, false) => "query_selector",
            (true, false) => "query_input",
            (false, true) => "query_selector_all",
            (true, true) => "query_input_all",
        };
        match args {
            [selector] => format!("__web::{name}({})", self.lent(selector)),
            [element, selector] => {
                let element = self.borrowed(element);
                format!("{element}.{name}({})", self.lent(selector))
            }
            _ => unreachable!("a query has a selector, and maybe an element"),
        }
    }

    pub(crate) fn part_text(&mut self, op: DomOp, args: &[Expr]) -> String {
        let [element, rest @ ..] = args else {
            unreachable!("every part belongs to an element");
        };
        let element = self.borrowed(element);
        // Strings are lent, and a condition is copied.
        let values: Vec<String> = rest
            .iter()
            .map(|value| match value.ty {
                Type::Boolean => self.whole(value),
                _ => self.lent(value),
            })
            .collect();
        let list = values.join(", ");
        let call = match op {
            DomOp::ClassAdd => format!("add_classes(&[{list}])"),
            DomOp::ClassRemove => format!("remove_classes(&[{list}])"),
            DomOp::ClassToggle if values.len() == 2 => format!("force_class({list})"),
            DomOp::ClassToggle => format!("toggle_class({list})"),
            DomOp::ClassContains => format!("has_class({list})"),
            DomOp::StyleRead => format!("style({list})"),
            DomOp::StyleWrite => format!("set_style({list})"),
            DomOp::StyleSetProperty => format!("set_style_property({list})"),
            DomOp::StyleGetProperty => format!("style_property({list})"),
            DomOp::StyleRemoveProperty => format!("remove_style_property({list})"),
            _ => unreachable!("not about a part of an element"),
        };
        format!("{element}.{call}")
    }

    pub(crate) fn set_timer_text(&mut self, repeats: bool, args: &[Expr]) -> String {
        let name = if repeats {
            "set_interval"
        } else {
            "set_timeout"
        };
        let callback = self.array_item(&args[0]);
        let delay = match args.get(1) {
            Some(delay) => self.whole(delay),
            None => "0.0".to_string(),
        };
        format!("__web::{name}({callback}, {delay})")
    }
}
