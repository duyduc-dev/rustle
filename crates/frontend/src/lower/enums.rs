//! `enum`: its declaration, and the names of its members.

use crate::ast::{EnumDecl, EnumMember, EnumValue, Type};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use oxc_syntax::operator::UnaryOperator;

const VALUE: &str = "the value of an enum member must be a whole number or a text written out";

impl Lowerer {
    /// Records an enum, so that its name is a type and `Name.Member` is a value.
    pub(crate) fn declare_enum(&mut self, node: &js::TSEnumDeclaration) -> Lowered<()> {
        if node.declare {
            return Err(self.error(node.span, "`declare` is not supported"));
        }
        let name = node.id.name.as_str();
        self.check_name(name, node.id.span)?;
        let program_name = self.claim(name);
        if self.types.contains_key(&program_name)
            || self.pending_aliases.contains(&program_name)
            || self.aliases.contains_key(&program_name)
        {
            return Err(self.error(node.id.span, format!("type `{name}` is declared twice")));
        }
        let mut members: Vec<EnumMember> = Vec::new();
        let mut text: Option<bool> = None;
        // What an unwritten value counts on from: the last number, plus one.
        let mut next: Option<i64> = Some(0);
        for member in &node.body.members {
            let js::TSEnumMemberName::Identifier(id) = &member.id else {
                return Err(self.error(member.span, "enum member names must be plain names"));
            };
            let member_name = id.name.as_str();
            if members.iter().any(|m| m.name == member_name) {
                let message = format!("`{member_name}` is declared twice in the enum `{name}`");
                return Err(self.error(id.span, message));
            }
            let value = match &member.initializer {
                None => match next {
                    Some(number) => EnumValue::Number(self.fits(member_name, number, id.span)?),
                    None => {
                        let message = format!(
                            "`{member_name}` needs a value: after a text, the numbers do not count on"
                        );
                        return Err(self.error(id.span, message));
                    }
                },
                Some(initial) => self.enum_value(member_name, initial)?,
            };
            let is_text = matches!(value, EnumValue::Text(_));
            if *text.get_or_insert(is_text) != is_text {
                return Err(self.error(member.span, "an enum holds only numbers or only texts"));
            }
            next = match &value {
                EnumValue::Number(number) => Some(i64::from(*number) + 1),
                EnumValue::Text(_) => None,
            };
            members.push(EnumMember {
                name: member_name.to_string(),
                value,
            });
        }
        self.file_mut()
            .types
            .insert(name.to_string(), program_name.clone());
        self.aliases
            .insert(program_name.clone(), Type::Enum(program_name.clone()));
        self.enums.push(EnumDecl {
            name: program_name,
            text: text.unwrap_or(false),
            members,
        });
        Ok(())
    }

    /// `= 5`, `= -1` or `= "up"`.
    fn enum_value(&self, member: &str, initial: &Expression) -> Lowered<EnumValue> {
        match initial {
            Expression::NumericLiteral(number) => self.whole(member, number.value, initial, false),
            Expression::UnaryExpression(unary)
                if unary.operator == UnaryOperator::UnaryNegation
                    && matches!(unary.argument, Expression::NumericLiteral(_)) =>
            {
                let Expression::NumericLiteral(number) = &unary.argument else {
                    unreachable!("just checked");
                };
                self.whole(member, number.value, initial, true)
            }
            Expression::StringLiteral(text) => Ok(EnumValue::Text(
                text.value.as_str().unwrap_or("").to_string(),
            )),
            other => Err(self.error(oxc_span::GetSpan::span(other), VALUE)),
        }
    }

    fn whole(
        &self,
        member: &str,
        value: f64,
        at: &Expression,
        negative: bool,
    ) -> Lowered<EnumValue> {
        let span = oxc_span::GetSpan::span(at);
        if value.fract() != 0.0 || !value.is_finite() {
            return Err(self.error(span, VALUE));
        }
        let signed = if negative { -value } else { value };
        Ok(EnumValue::Number(self.fits(member, signed as i64, span)?))
    }

    fn fits(&self, member: &str, number: i64, span: oxc_span::Span) -> Lowered<i32> {
        i32::try_from(number).map_err(|_| {
            self.error(
                span,
                format!("the value of `{member}` does not fit in an `i32`"),
            )
        })
    }

    /// The program's name of the enum that `expression` is, if it is the name of
    /// one: not a variable of the same name.
    pub(crate) fn enum_object(&self, expression: &Expression) -> Option<String> {
        let Expression::Identifier(id) = expression else {
            return None;
        };
        let name = id.name.as_str();
        if self.find(name).is_some() {
            return None;
        }
        let program_name = self.type_named(name)?;
        self.enums
            .iter()
            .any(|declared| declared.name == program_name)
            .then(|| program_name.to_string())
    }

    /// Like `enum_object`, for a place that uses the enum's members as values: an
    /// enum imported with `import type` can only be used as a type.
    pub(crate) fn enum_value_object(&self, expression: &Expression) -> Lowered<Option<String>> {
        let Some(name) = self.enum_object(expression) else {
            return Ok(None);
        };
        if let Expression::Identifier(id) = expression {
            let written = id.name.as_str();
            if self.file().type_only.contains(written) {
                let message = format!(
                    "`{written}` was imported with `import type`, so it can only be used as a type"
                );
                return Err(self
                    .error(id.span, message)
                    .with_help("remove `type` from its import"));
            }
        }
        Ok(Some(name))
    }

    /// The enum with this program name.
    pub(crate) fn enum_declared(&self, program_name: &str) -> Option<&EnumDecl> {
        self.enums
            .iter()
            .find(|declared| declared.name == program_name)
    }
}

impl Lowerer {
    /// `case Color.Red:`: the number or text that the member is.
    pub(crate) fn enum_label(&self, test: &Expression) -> Option<crate::ast::Label> {
        let Expression::StaticMemberExpression(member) = test else {
            return None;
        };
        let name = self.enum_object(&member.object)?;
        let declared = self.enum_declared(&name)?;
        let found = declared
            .members
            .iter()
            .find(|found| found.name == member.property.name.as_str())?;
        Some(match &found.value {
            EnumValue::Number(number) => crate::ast::Label::Number(f64::from(*number)),
            EnumValue::Text(text) => crate::ast::Label::Text(text.clone()),
        })
    }
}

impl Lowerer {
    /// `[Color.Red]: ...` in an object literal: the text of the member's value, which
    /// is the name of the property.
    pub(crate) fn enum_key_text(&self, key: &Expression) -> Option<String> {
        let Expression::StaticMemberExpression(member) = key else {
            return None;
        };
        let name = self.enum_object(&member.object)?;
        let found = self
            .enum_declared(&name)?
            .members
            .iter()
            .find(|found| found.name == member.property.name.as_str())?;
        Some(match &found.value {
            EnumValue::Number(number) => number.to_string(),
            EnumValue::Text(text) => text.clone(),
        })
    }
}
