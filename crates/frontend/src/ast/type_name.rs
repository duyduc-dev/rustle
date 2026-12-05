//! How a type is written in source.

use crate::ast::{Access, Type};

/// How a type is written in source.
pub fn type_name(ty: &Type) -> String {
    let name = match ty {
        Type::Array(element, access) => {
            let element_name = type_name(element);
            let before = match access {
                Access::Full => "",
                Access::ReadOnly => "readonly ",
            };
            return match **element {
                Type::Array(_, Access::ReadOnly)
                | Type::Nullable(..)
                | Type::Union(_)
                | Type::Tagged(_)
                | Type::Text(_)
                | Type::Function { .. } => {
                    format!("{before}({element_name})[]")
                }
                _ => format!("{before}{element_name}[]"),
            };
        }
        Type::Nullable(inner, nothing) => {
            let inner_name = type_name(inner);
            let word = nothing.word();
            return match **inner {
                Type::Function { .. } => format!("({inner_name}) | {word}"),
                _ => format!("{inner_name} | {word}"),
            };
        }
        Type::Union(members) => {
            let members: Vec<String> = members.iter().map(type_name).collect();
            return members.join(" | ");
        }
        Type::Tagged(names) => return names.join(" | "),
        Type::Text(texts) => {
            let texts: Vec<String> = texts.iter().map(|text| format!("{text:?}")).collect();
            return texts.join(" | ");
        }
        Type::Function { params, returns } => {
            let params: Vec<String> = params.iter().map(type_name).collect();
            return format!("({}) => {}", params.join(", "), type_name(returns));
        }
        Type::Tuple(items) => {
            let items: Vec<String> = items.iter().map(type_name).collect();
            return format!("[{}]", items.join(", "));
        }
        Type::Param(name) => return name.clone(),
        Type::Applied(name, args) => {
            let args: Vec<String> = args.iter().map(type_name).collect();
            return format!("{name}<{}>", args.join(", "));
        }
        Type::Object(name) => return name.clone(),
        Type::Enum(name) => return name.clone(),
        Type::Error => "Error",
        Type::RegExp => "RegExp",
        Type::Date => "Date",
        Type::WeakRef(target) => return format!("WeakRef<{}>", type_name(target)),
        Type::Record(value, key) => {
            return format!("Record<{}, {}>", key.describe(), type_name(value));
        }
        Type::Map(key, value) => return format!("Map<{}, {}>", type_name(key), type_name(value)),
        Type::Set(item) => return format!("Set<{}>", type_name(item)),
        Type::Number => "number",
        Type::I32 => "i32",
        Type::Boolean => "boolean",
        Type::String => "string",
        Type::Void => "void",
        Type::Never => "never",
        Type::Element => "HTMLElement",
        Type::Input => "HTMLInputElement",
        Type::KeyboardEvent => "KeyboardEvent",
        Type::SubmitEvent => "SubmitEvent",
        Type::Rect => "DOMRect",
    };
    name.to_string()
}
