//! Calls into the browser runtime, `__web`.

use tsrs_checker::typed::{DomOp, Expr, ExprKind};

use crate::Generator;

impl Generator {
    pub(crate) fn dom(&mut self, op: DomOp, args: &[Expr]) -> String {
        match (op, args) {
            (DomOp::GetElementById, [id]) => {
                format!("__web::get_element_by_id(&{})", self.borrowed(id))
            }
            (DomOp::CreateElement, [tag]) => {
                format!("__web::create_element(&{})", self.borrowed(tag))
            }
            (DomOp::AppendChild, [parent, child]) => {
                let parent = self.borrowed(parent);
                format!("{parent}.append_child(&{})", self.borrowed(child))
            }
            (DomOp::Text, [element]) => format!("{}.text_content()", self.borrowed(element)),
            (DomOp::SetText, [element, value]) => {
                let element = self.borrowed(element);
                format!("{element}.set_text_content({})", self.expression(value))
            }
            (DomOp::AppendText, [element, value]) => self.append_text(element, value),
            (DomOp::OnClick, [element, listener]) => {
                let element = self.borrowed(element);
                format!("{element}.on_click({})", self.expression(listener))
            }
            _ => unreachable!("the checker gives each operation its arguments"),
        }
    }

    /// `element.textContent += value`. As in JS, the element is found once, and
    /// its text is read before `value` is worked out.
    fn append_text(&mut self, element: &Expr, value: &Expr) -> String {
        self.uses_str = true;
        let simple = matches!(element.kind, ExprKind::Variable(_));
        // A name of its own must own the element: a borrowed one might come from
        // a temporary value that is gone by the next line.
        let target = if simple {
            self.borrowed(element)
        } else {
            self.expression(element)
        };
        let name = if simple { target.as_str() } else { "__element" };
        let value = self.borrowed(value);
        let write =
            format!("{name}.set_text_content(Str::concat(&[&{name}.text_content(), &{value}]))");
        if simple {
            write
        } else {
            format!("{{\n    let __element = {target};\n    {write};\n}}")
        }
    }
}
