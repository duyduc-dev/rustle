//! `for ... of`.

use crate::generator::{Generator, LoopLabels, NamedLoop};
use crate::names::rust_name;
use crate::statements::Jump;
use crate::statements::continues_in_switch;
use crate::statements::jumps_to;
use tsrs_checker::typed::{CollectionMethod, Expr, ExprKind, LoopVariable, Stmt, Type};

impl Generator {
    pub(crate) fn for_of(
        &mut self,
        first: &LoopVariable,
        second: Option<&LoopVariable>,
        iterable: &Expr,
        body: &[Stmt],
        named: Option<&str>,
    ) {
        let iterable_type = iterable.ty.clone();
        // `for (const k in record)` skips a key that was deleted before its turn.
        let skip_deleted = match &iterable.kind {
            ExprKind::CollectionCall {
                object,
                method: CollectionMethod::InKeys,
                ..
            } if matches!(object.kind, ExprKind::Variable(_) | ExprKind::This) => {
                Some(self.borrowed(object))
            }
            _ => None,
        };
        let iterable = self.borrowed(iterable);
        // Inside a `switch`, `continue` may have to name this loop.
        let named_jump = named
            .is_some_and(|l| jumps_to(body, l, Jump::Break) || jumps_to(body, l, Jump::Continue));
        let label = (continues_in_switch(body) || named_jump).then(|| {
            self.loop_count += 1;
            format!("'loop{}", self.loop_count)
        });
        let label_made = label.is_some();
        let before = label
            .as_ref()
            .map_or(String::new(), |label| format!("{label}: "));
        let pattern = |variable: &LoopVariable| {
            let mutable = if variable.mutable { "mut " } else { "" };
            format!("{mutable}{}", rust_name(&variable.name))
        };
        // A map gives its pairs as tuples, which are taken apart right here.
        let (pattern, walk) = match second {
            Some(second) => {
                let pair = format!("({}, {})", pattern(first), pattern(second));
                // A record goes through its pairs as `Object.entries` orders them.
                let walk = if matches!(iterable_type, Type::Record(..)) {
                    "object_entries"
                } else {
                    "entries"
                };
                (pair, walk)
            }
            None => (pattern(first), "iter"),
        };
        self.line(&format!("{before}for {pattern} in {iterable}.{walk}() {{"));
        if let (Some(name), Some(label)) = (named, &label) {
            self.named.push(NamedLoop {
                label: name.to_string(),
                break_to: format!("break {label};"),
                continue_to: format!("continue {label};"),
            });
        }
        // Otherwise `break` and `continue` mean the same as in the source.
        self.loops.push(LoopLabels {
            on_break: None,
            on_continue: label.map(|label| format!("continue {label};")),
        });
        let (first_type, second_type) = match &iterable_type {
            // The `entries()` of an array: each position with its item.
            Type::Array(element, _) if second.is_some() => (Type::I32, Some((**element).clone())),
            Type::Array(element, _) | Type::Set(element) => ((**element).clone(), None),
            Type::Map(key, value) => ((**key).clone(), Some((**value).clone())),
            Type::Record(value, _) => (Type::String, Some((**value).clone())),
            // Going through a string gives strings.
            other => (other.clone(), None),
        };
        self.new_cell(first, &first_type);
        if let (Some(second), Some(ty)) = (second, second_type) {
            self.new_cell(second, &ty);
        }
        if let Some(record) = skip_deleted {
            self.line(&format!(
                "if !{record}.has(&{}) {{ continue; }}",
                rust_name(&first.name)
            ));
        }
        self.block(body);
        self.loops.pop();
        if named.is_some() && label_made {
            self.named.pop();
        }
        self.line("}");
    }

    /// A variable that a closure shares and something assigns gets a new cell
    /// each time around.
    fn new_cell(&mut self, variable: &LoopVariable, ty: &Type) {
        if !variable.shared {
            return;
        }
        let (ty, cell) = self.cell(ty);
        let name = rust_name(&variable.name);
        self.depth += 1;
        self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
        self.depth -= 1;
    }
}
