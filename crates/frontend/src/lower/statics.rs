//! `static` members of classes. Nothing of them belongs to an object, so each
//! field is a variable of the top level and each method a function, under a
//! name of tsrs's own.

use crate::ast::Function;
use crate::lower::{Declared, FunctionKind, GlobalName, Lowered, Lowerer, TopLevel, Written};
use oxc_ast::ast::{self as js, ClassElement, PropertyKey, TSAccessibility};
use oxc_span::GetSpan;
use std::collections::HashSet;

/// One `static` member.
#[derive(Clone)]
pub(crate) struct Static {
    /// What the variable or function is called in the program.
    pub(crate) program_name: String,
    pub(crate) field: bool,
    /// For `static get name()` and `static set name(v)`: the functions that
    /// read and write it. Such a member is no field and no method.
    pub(crate) getter: Option<String>,
    pub(crate) setter: Option<String>,
    pub(crate) readonly: bool,
    pub(crate) private: bool,
    /// The file of its class, and where the class starts in it.
    pub(crate) declared: (usize, u32),
}

/// What runs when the class is set up: a `static` field gets its value, a
/// `static { ... }` block runs.
pub(crate) enum StaticStep<'a, 'b> {
    Field(&'b js::PropertyDefinition<'a>),
    Block(&'b js::StaticBlock<'a>),
}

/// The `static` fields and blocks of a class, in the order written.
pub(crate) fn static_steps<'a, 'b>(
    class: &'b js::Class<'a>,
) -> impl Iterator<Item = StaticStep<'a, 'b>> {
    class.body.body.iter().filter_map(|element| match element {
        ClassElement::PropertyDefinition(property) if property.r#static => {
            Some(StaticStep::Field(property))
        }
        ClassElement::StaticBlock(block) => Some(StaticStep::Block(block)),
        _ => None,
    })
}

impl Lowerer {
    /// Records the names of a class's `static` members, before any code is
    /// lowered, and adds its static methods to the functions.
    pub(crate) fn declare_statics<'a, 'b>(
        &mut self,
        class: &'b js::Class<'a>,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<()> {
        let written = class.id.as_ref().expect("checked when registered").name;
        let class_name = self.own_name(written.as_str());
        let declared = (self.current, class.span.start);
        // Static names are apart from those of the objects' members.
        let mut names = HashSet::new();
        for element in &class.body.body {
            let is_static = matches!(element, ClassElement::PropertyDefinition(node) if node.r#static)
                || matches!(element, ClassElement::MethodDefinition(node) if node.r#static)
                || matches!(element, ClassElement::StaticBlock(_));
            if is_static && class.type_parameters.is_some() {
                let message = "a generic class cannot have `static` members yet";
                return Err(self.error(element.span(), message));
            }
            let (key, field, readonly, accessibility) = match element {
                ClassElement::PropertyDefinition(node) if node.r#static => {
                    self.check_static_field(node)?;
                    (&node.key, true, node.readonly, node.accessibility)
                }
                ClassElement::MethodDefinition(node) if node.r#static => {
                    self.check_member_modifiers(node, false)?;
                    if node.kind == js::MethodDefinitionKind::Constructor {
                        let message = "a constructor cannot be `static`";
                        return Err(self.error(node.span, message));
                    }
                    (&node.key, false, false, node.accessibility)
                }
                _ => continue,
            };
            let accessor = match element {
                ClassElement::MethodDefinition(node)
                    if node.kind != js::MethodDefinitionKind::Method =>
                {
                    Some(node.kind == js::MethodDefinitionKind::Get)
                }
                _ => None,
            };
            // The second of a getter and a setter of one name is not a repeat.
            let member = match (accessor, key) {
                (Some(is_getter), PropertyKey::StaticIdentifier(id))
                    if self
                        .statics
                        .get(&(class_name.clone(), id.name.to_string()))
                        .is_some_and(|known| {
                            (known.getter.is_some() || known.setter.is_some())
                                && if is_getter {
                                    known.getter.is_none()
                                } else {
                                    known.setter.is_none()
                                }
                        }) =>
                {
                    id.name.to_string()
                }
                _ => self.member_name(key, &mut names)?,
            };
            let program_name = self.static_name(&class_name, written.as_str(), &member);
            if field {
                let global = GlobalName {
                    constant: readonly,
                    ready: false,
                };
                self.globals.insert(program_name.clone(), global);
            } else {
                self.function_names.insert(program_name.clone());
            }
            if let ClassElement::MethodDefinition(node) = element {
                found.functions.push(Declared {
                    written: Written::Static(node, class_name.clone()),
                    name: program_name.clone(),
                    exported: false,
                });
            }
            if let Some(is_getter) = accessor {
                let key = (class_name.clone(), member.clone());
                let mut entry = self.statics.get(&key).cloned().unwrap_or(Static {
                    program_name: program_name.clone(),
                    field: false,
                    getter: None,
                    setter: None,
                    readonly: false,
                    private: accessibility == Some(TSAccessibility::Private),
                    declared,
                });
                if is_getter {
                    entry.getter = Some(program_name);
                } else {
                    entry.setter = Some(program_name);
                }
                self.statics.insert(key, entry);
                continue;
            }
            let entry = Static {
                program_name,
                field,
                getter: None,
                setter: None,
                readonly,
                private: accessibility == Some(TSAccessibility::Private),
                declared,
            };
            self.statics.insert((class_name.clone(), member), entry);
        }
        Ok(())
    }

    pub(crate) fn static_method(
        &mut self,
        node: &js::MethodDefinition,
        name: String,
        class: String,
    ) -> Lowered<Function> {
        self.current_class = Some(class);
        self.in_static = true;
        let kind = if node.kind == js::MethodDefinitionKind::Set {
            FunctionKind::Setter
        } else {
            FunctionKind::Plain
        };
        let function = self.function(&node.value, name, false, kind);
        self.in_static = false;
        self.current_class = None;
        let mut function = function?;
        function.pos = self.position(node.key.span());
        Ok(function)
    }

    /// A name that nothing in the source can have. Errors show `Class.member`.
    fn static_name(&mut self, class: &str, written_class: &str, member: &str) -> String {
        let mut name = format!("__{class}__{member}");
        // `A__b` and `c` would otherwise read like `A` and `b__c`.
        while self.globals.contains_key(&name) || self.function_names.contains(&name) {
            name.push('_');
        }
        let file = self.file().name.clone();
        let written = format!("{written_class}.{member}");
        self.renamed.add_member(name.clone(), written, file);
        name
    }

    fn check_static_field(&self, node: &js::PropertyDefinition) -> Lowered<()> {
        let unsupported = if node.declare {
            Some("`declare` is not supported")
        } else if node.definite {
            Some("`!` declarations are not supported")
        } else if node.r#override {
            Some("`override` is not supported")
        } else if !node.decorators.is_empty() {
            Some("decorators are not supported")
        } else if node.accessibility == Some(TSAccessibility::Protected) {
            Some("`protected` is not supported on `static` members")
        } else {
            None
        };
        match unsupported {
            Some(message) => Err(self.error(node.span(), message)),
            None => Ok(()),
        }
    }
}
