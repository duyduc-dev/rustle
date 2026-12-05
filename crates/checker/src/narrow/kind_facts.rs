//! What a test of a `kind`, of truthiness or of a type proves.

use crate::narrow::Kind;
use crate::narrow::Kinds;
use crate::narrow::Narrowed;
use crate::narrow::can_narrow;
use crate::narrow::facts::Facts;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Nothing, Type};

impl Checker {
    /// The facts from `text === "a"`, where `text` is declared as `string`: when
    /// true it is that text. When false nothing is known.
    pub(crate) fn text_facts(&self, id: BindingId, text: &[u16]) -> Facts {
        let declared = self.variables.get(&id);
        if declared != Some(&Type::String) || self.assigned_by_closures.contains(&id) {
            return Facts::default();
        }
        let text = String::from_utf16_lossy(text);
        Facts {
            when_true: Narrowed::from([(id, Kinds::from([Kind::Text(text)]))]),
            when_false: Narrowed::new(),
        }
    }

    /// What a case that names these texts tells about its subject, if that is a
    /// variable declared as `string`.
    pub(crate) fn text_known(&self, id: BindingId, texts: &[String]) -> Option<(BindingId, Kinds)> {
        if self.variables.get(&id) != Some(&Type::String) || self.assigned_by_closures.contains(&id)
        {
            return None;
        }
        Some((id, texts.iter().cloned().map(Kind::Text).collect()))
    }

    /// The facts from `object.kind === tag`.
    pub(crate) fn kind_facts(
        &self,
        object: &ast::Expr,
        field: &str,
        tag: &str,
        boolean: bool,
    ) -> Facts {
        let Some(id) = self.narrowing_id(object) else {
            return Facts::default();
        };
        let declared = match self.variables.get(&id) {
            Some(Type::Nullable(inner, _)) => &**inner,
            Some(other) => other,
            None => return Facts::default(),
        };
        let Type::Tagged(members) = declared else {
            return Facts::default();
        };
        if self.union_field(members) != field || self.union_flag(members) != boolean {
            return Facts::default();
        }
        match self.member_with_tag(members, tag) {
            Some(member) => self.check_of(id, Kinds::from([Kind::Object(member)])),
            None => Facts::default(),
        }
    }

    /// The facts from `"name" in object`, for a union of objects: when true it is
    /// the one member that has the property.
    pub(crate) fn in_facts(&self, object: &ast::Expr, name: &str) -> Facts {
        let Some(id) = self.narrowing_id(object) else {
            return Facts::default();
        };
        let declared = match self.variables.get(&id) {
            Some(Type::Nullable(inner, _)) => &**inner,
            Some(other) => other,
            None => return Facts::default(),
        };
        let Type::Tagged(members) = declared else {
            return Facts::default();
        };
        match self.member_with_field(members, name) {
            Ok(member) => self.check_of(id, Kinds::from([Kind::Object(member)])),
            Err(_) => Facts::default(),
        }
    }

    /// The facts from `x instanceof Class`, where `x` is a variable that holds an
    /// interface or a base class: when true it is that class. When false nothing
    /// is known (another class may extend it).
    pub(crate) fn instance_facts(&self, value: &ast::Expr, class: &str) -> Facts {
        let Some(id) = self.narrowing_id(value) else {
            return Facts::default();
        };
        if self.assigned_by_closures.contains(&id) {
            return Facts::default();
        }
        let subject = match self.variables.get(&id) {
            Some(Type::Nullable(inner, _)) => &**inner,
            Some(other) => other,
            None => return Facts::default(),
        };
        // An `Error` that has been shown to be an object of a class.
        if *subject == Type::Error && self.types.get(class).is_some_and(|info| info.error) {
            return Facts {
                when_true: Narrowed::from([(id, Kinds::from([Kind::Instance(class.to_string())]))]),
                when_false: Narrowed::new(),
            };
        }
        let Type::Object(interface) = subject else {
            return Facts::default();
        };
        let is_it = interface != class
            && self.types.get(interface).is_some_and(|info| info.is_trait)
            && self
                .types
                .get(class)
                .is_some_and(|info| info.implements.contains(interface));
        if !is_it {
            return Facts::default();
        }
        Facts {
            when_true: Narrowed::from([(id, Kinds::from([Kind::Instance(class.to_string())]))]),
            when_false: Narrowed::new(),
        }
    }

    /// What `if (x)` proves. True, `x` is there. False, it is `null` only if
    /// what it may hold otherwise always counts as true: `0` and `""` do not.
    pub(super) fn truthy_facts(&self, id: BindingId) -> Facts {
        let Some(Type::Nullable(inner, _)) = self.variables.get(&id) else {
            return Facts::default();
        };
        let counts_always = matches!(
            **inner,
            Type::Object(_)
                | Type::Tagged(_)
                | Type::Array(..)
                | Type::Map(..)
                | Type::Record(..)
                | Type::Set(_)
                | Type::Function { .. }
                | Type::Element
                | Type::Input
                | Type::KeyboardEvent
                | Type::SubmitEvent
                | Type::Rect
        );
        let both = Kinds::from([Kind::Null, Kind::Undefined]);
        let mut facts = self.check_of(id, both).negated();
        if !counts_always {
            facts.when_false = Narrowed::default();
        }
        facts
    }

    /// The kinds that `written`, a `null` or `undefined` or `== null`, stands for
    /// in the variable `id`: only a type that may be both tells them apart.
    pub(crate) fn nothing_kinds(&self, id: BindingId, written: &ast::Expr) -> Kinds {
        let both = matches!(
            self.variables.get(&id),
            Some(Type::Nullable(_, Nothing::Both))
        );
        match &written.kind {
            ExprKind::Undefined if both => Kinds::from([Kind::Undefined]),
            ExprKind::NullOrUndefined => Kinds::from([Kind::Null, Kind::Undefined]),
            _ => Kinds::from([Kind::Null]),
        }
    }

    /// The facts from a check that is true when a variable holds one of `kinds`.
    pub(crate) fn check_of(&self, id: BindingId, kinds: Kinds) -> Facts {
        let Some(declared) = self.variables.get(&id) else {
            return Facts::default();
        };
        // A closure may change it at any call, so nothing is ever known about it.
        if !can_narrow(declared) || self.assigned_by_closures.contains(&id) {
            return Facts::default();
        }
        let all = kinds_of(declared);
        Facts {
            when_true: Narrowed::from([(id, &all & &kinds)]),
            when_false: Narrowed::from([(id, &all - &kinds)]),
        }
    }

    /// What a variable can hold after being given `checked`, which came from
    /// `value`.
    pub(crate) fn kinds_given(&self, value: &ast::Expr, checked: &typed::Expr) -> Kinds {
        let both = matches!(checked.ty, Type::Nullable(_, Nothing::Both));
        let mut kinds = match &checked.kind {
            // A `null` or a `T` put into a `T | null | undefined`.
            typed::ExprKind::Wrap(inner) if both => match &inner.kind {
                typed::ExprKind::Null => Kinds::from([Kind::Null]),
                typed::ExprKind::Wrap(value) => kinds_of(&value.ty),
                _ => kinds_of(&inner.ty),
            },
            typed::ExprKind::Null if both => Kinds::from([Kind::Undefined]),
            // The same value seen as another type: it is of a kind both allow.
            typed::ExprKind::Convert(inner)
            | typed::ExprKind::Wrap(inner)
            | typed::ExprKind::WidenNullable(inner) => {
                &kinds_of(&checked.ty) & &kinds_of(&inner.ty)
            }
            typed::ExprKind::Null => Kinds::from([Kind::Null]),
            _ => kinds_of(&checked.ty),
        };
        if let ExprKind::Variable { id, .. } = &value.kind
            && let Some(known) = self.narrowed.get(id)
        {
            kinds.retain(|kind| known.contains(kind));
        }
        kinds
    }
}
