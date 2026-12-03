//! Reading through a union.

use crate::expressions::peek_layers;
use crate::generator::Generator;
use crate::needs::Need;
use crate::types::read_type;
use crate::unions::accessor;
use crate::unions::members_of;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// For an object taken out of a union that is only going to be read: a
    /// reference to it, such as `shape.as_Circle()`.
    pub(crate) fn lent_object(&mut self, value: &Expr, to: &Type) -> Option<String> {
        let Type::Object(_) = to else {
            return None;
        };
        let (inner, nullable) = match &value.ty {
            Type::Nullable(inner, _) => (&**inner, true),
            other => (other, false),
        };
        let peek = peek_layers(&value.ty);
        let members = members_of(inner)?;
        let position = members.iter().position(|member| member == to)?;
        self.used(&members).accessed.insert(position);
        let mut base = self.borrowed(value);
        if nullable {
            base.push_str(peek);
        }
        Some(format!("{base}.{}()", accessor(to)))
    }

    /// A narrowed union has the same `kind`, and perhaps the same property, as
    /// the one it came from, which can then be asked without moving it into a
    /// smaller enum.
    pub(crate) fn unnarrowed<'a>(
        &self,
        object: &'a Expr,
        field: Option<(&str, &Type)>,
    ) -> &'a Expr {
        let ExprKind::Convert(whole) = &object.kind else {
            return object;
        };
        let (Type::Tagged(_), Type::Tagged(all)) = (&object.ty, &whole.ty) else {
            return object;
        };
        let everywhere = field.is_none_or(|(field, ty)| {
            all.iter().all(|member| {
                let stored = self.field_types.get(&(member.clone(), field.to_string()));
                stored.map(read_type) == Some(ty)
            })
        });
        if everywhere { whole } else { object }
    }

    /// `object.kind`
    pub(crate) fn kind(&mut self, object: &Expr) -> String {
        self.need(Need::Str);
        let object = self.unnarrowed(object, None);
        match (&object.ty, members_of(&object.ty)) {
            (_, Some(members)) => self.used(&members).kind = true,
            (Type::Object(name), None) => {
                self.kinds_asked.insert(name.clone());
            }
            _ => unreachable!("the checker only asks objects"),
        }
        format!("{}.kind()", self.borrowed(object))
    }

    /// A property that every member of a union has.
    pub(crate) fn shared_field(&mut self, object: &Expr, field: &str, ty: &Type) -> String {
        let object = self.unnarrowed(object, Some((field, ty)));
        let members = members_of(&object.ty).expect("the checker gives a union");
        // Registers whatever the property's type needs.
        self.type_text(ty);
        self.used(&members)
            .shared
            .insert(field.to_string(), ty.clone());
        format!("{}.get_{field}()", self.borrowed(object))
    }
}
