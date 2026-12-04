//! Working out what `type` names stand for.

use crate::ast::Type;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::RESERVED_TYPES;
use crate::types::RUST_ONLY_TYPES;
use crate::types::TypeSource;
use crate::types::{is_signature_alias, sole_call_signature, sole_index_signature};

pub(crate) fn without_null(ty: &Type) -> &Type {
    match ty {
        Type::Nullable(inner, _) => inner,
        other => other,
    }
}

impl Lowerer {
    /// Works out what every `type` name stands for. One may use another that
    /// comes later, so this goes round until nothing more can be worked out.
    pub(crate) fn resolve_aliases(&mut self, sources: &[(usize, &TypeSource)]) -> Lowered<()> {
        while !self.pending_aliases.is_empty() {
            let mut progressed = false;
            let mut stuck = None;
            for &(file, source) in sources {
                let (id, parameters, annotation) = match source {
                    TypeSource::Alias(node) => (
                        &node.id,
                        node.type_parameters.as_deref(),
                        Some(&node.type_annotation),
                    ),
                    TypeSource::Interface(node) if is_signature_alias(node) => {
                        (&node.id, node.type_parameters.as_deref(), None)
                    }
                    _ => continue,
                };
                // Its names mean what they mean in its own file.
                self.current = file;
                let written = id.name.as_str();
                let name = self.own_name(written);
                if !self.pending_aliases.contains(&name) {
                    continue;
                }
                self.waiting.set(false);
                let generic = match parameters {
                    Some(parameters) => Some(self.parameter_names(parameters)?),
                    None => None,
                };
                // Its type parameters mean the holes to fill in at each use.
                let outer =
                    std::mem::replace(&mut self.type_params, generic.clone().unwrap_or_default());
                let lowered = match (source, annotation) {
                    (_, Some(annotation)) => self.value_type(annotation),
                    (TypeSource::Interface(node), None) => {
                        match (sole_call_signature(node), sole_index_signature(node)) {
                            (Some(call), _) => self.call_signature_type(call),
                            (None, Some(index)) => self.index_signature_type(index),
                            (None, None) => unreachable!("checked above"),
                        }
                    }
                    _ => unreachable!("an interface comes here only with a call signature"),
                };
                self.type_params = outer;
                match lowered {
                    Ok(ty) if generic.is_some() => {
                        self.pending_aliases.remove(&name);
                        self.generic_aliases
                            .insert(name, (generic.unwrap_or_default(), ty));
                        progressed = true;
                    }
                    Ok(ty) => {
                        if matches!(without_null(&ty), Type::Tagged(_))
                            && RESERVED_TYPES.contains(&written)
                            && !RUST_ONLY_TYPES.contains(&written)
                        {
                            let message = format!("`{written}` is a reserved type name");
                            let help = "the generated Rust already uses this name: pick another";
                            return Err(self.error(id.span, message).with_help(help));
                        }
                        if let Type::Tagged(members) = without_null(&ty)
                            && !self.union_names.iter().any(|(_, known)| known == members)
                        {
                            self.union_names.push((name.clone(), members.clone()));
                        }
                        self.pending_aliases.remove(&name);
                        self.aliases.insert(name, ty);
                        progressed = true;
                    }
                    // It uses a name that is not worked out yet.
                    Err(_) if self.waiting.get() => stuck = Some((file, id.span, written)),
                    Err(error) => return Err(error),
                }
            }
            if !progressed && let Some((file, span, name)) = stuck {
                self.current = file;
                return Err(self
                    .error(span, format!("type `{name}` refers to itself"))
                    .with_help("only an object type can contain itself, in a property"));
            }
        }
        Ok(())
    }
}
