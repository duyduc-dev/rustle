//! `classList` and `style`, two parts of an element.

use crate::dom::dom;
use crate::expressions::string_literal;
use crate::state::Checker;
use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::{self, AssignOp, ExprKind, Pos, Type};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Part {
    ClassList,
    Style,
}

/// `x.classList` or `x.style`: the `x`, and which part. Whether `x` is an element
/// is for the caller to find out.
pub(crate) fn part_of(expr: &ast::Expr) -> Option<(&ast::Expr, Part)> {
    let ExprKind::Member { object, property } = &expr.kind else {
        return None;
    };
    let part = match property.as_str() {
        "classList" => Part::ClassList,
        "style" => Part::Style,
        _ => return None,
    };
    Some((object, part))
}

/// The properties of a style that can be named after a dot.
const STYLES: &[&str] = &[
    "alignItems",
    "alignSelf",
    "background",
    "backgroundColor",
    "border",
    "borderColor",
    "borderRadius",
    "borderStyle",
    "borderWidth",
    "bottom",
    "boxShadow",
    "boxSizing",
    "color",
    "cursor",
    "display",
    "flex",
    "flexDirection",
    "flexWrap",
    "font",
    "fontFamily",
    "fontSize",
    "fontStyle",
    "fontWeight",
    "gap",
    "gridTemplateColumns",
    "gridTemplateRows",
    "height",
    "justifyContent",
    "left",
    "letterSpacing",
    "lineHeight",
    "listStyle",
    "margin",
    "marginBottom",
    "marginLeft",
    "marginRight",
    "marginTop",
    "maxHeight",
    "maxWidth",
    "minHeight",
    "minWidth",
    "opacity",
    "outline",
    "overflow",
    "overflowX",
    "overflowY",
    "padding",
    "paddingBottom",
    "paddingLeft",
    "paddingRight",
    "paddingTop",
    "pointerEvents",
    "position",
    "right",
    "textAlign",
    "textDecoration",
    "textTransform",
    "top",
    "transform",
    "transition",
    "userSelect",
    "verticalAlign",
    "visibility",
    "whiteSpace",
    "width",
    "wordBreak",
    "zIndex",
];

const CLASS_HELP: &str = "`classList` supports `add`, `remove`, `toggle` and `contains`";
const STYLE_HELP: &str = "`style` supports `setProperty`, `getPropertyValue`, `removeProperty` \
     and properties such as `style.color`";

impl Checker {
    /// `element.classList.name(args)` or `element.style.name(args)`
    pub(crate) fn part_method(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        part: Part,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        use Type::{Boolean, String, Void};
        // What the method does, what it takes, how many of those it needs, and
        // what it gives.
        let (op, params, required, result): (_, &[Type], _, _) = match (part, method) {
            (Part::ClassList, "add") => (DomOp::ClassAdd, &[String], 1, Void),
            (Part::ClassList, "remove") => (DomOp::ClassRemove, &[String], 1, Void),
            (Part::ClassList, "toggle") => (DomOp::ClassToggle, &[String, Boolean], 1, Boolean),
            (Part::ClassList, "contains") => (DomOp::ClassContains, &[String], 1, Boolean),
            (Part::Style, "setProperty") => (DomOp::StyleSetProperty, &[String, String], 2, Void),
            (Part::Style, "getPropertyValue") => (DomOp::StyleGetProperty, &[String], 1, String),
            // JS returns the old value. Nothing is returned here.
            (Part::Style, "removeProperty") => (DomOp::StyleRemoveProperty, &[String], 1, Void),
            _ => {
                let (name, help) = match part {
                    Part::ClassList => ("classList", CLASS_HELP),
                    Part::Style => ("style", STYLE_HELP),
                };
                let message = format!("method `{method}` is not supported on `{name}`");
                return self.fail_with_help(pos, message, help);
            }
        };
        // `add` and `remove` take any number of names.
        let many = matches!(op, DomOp::ClassAdd | DomOp::ClassRemove);
        let most = if many { usize::MAX } else { params.len() };
        self.argument_range(pos, method, args.len(), required, most)?;
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .enumerate()
            .map(|(at, arg)| self.expect(arg, &params[at.min(params.len() - 1)]))
            .collect();
        let mut values = vec![element];
        for value in checked {
            values.push(value?);
        }
        Some(dom(op, result, values))
    }

    /// `element.style.name`
    pub(crate) fn style_property(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let name = self.style_name(pos, name)?;
        Some(dom(DomOp::StyleRead, Type::String, vec![element, name]))
    }

    /// `element.style.name = value`
    pub(crate) fn style_assignment(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        name: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let value = self.expect(value, &Type::String);
        if op != AssignOp::Set {
            return self.fail(pos, "a style property can only be assigned with `=`");
        }
        let name = self.style_name(pos, name)?;
        let call = dom(DomOp::StyleWrite, Type::Void, vec![element, name, value?]);
        Some(typed::StmtKind::Call(call))
    }

    /// The name of a style property, as a value to pass on.
    fn style_name(&mut self, pos: Pos, name: &str) -> Option<typed::Expr> {
        if !STYLES.contains(&name) {
            let message = format!("style property `{name}` is not supported");
            let help = "use `style.setProperty(\"the-css-name\", value)` for any other";
            return self.fail_with_help(pos, message, help);
        }
        Some(string_literal(name.encode_utf16().collect()))
    }
}
