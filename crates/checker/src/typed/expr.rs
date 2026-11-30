//! An expression with its type, and the parts some expressions are made of.

use crate::typed::ExprKind;
use crate::typed::Type;

// `Clone` lets codegen build `a[i] + v` out of the parts of `a[i] += v`.
#[derive(Debug, Clone)]
pub struct Expr {
    pub ty: Type,
    pub kind: ExprKind,
}

/// A part of an object literal with a `...`, in the order written.
#[derive(Debug, Clone)]
pub enum ObjectPart {
    /// Every property of another object of the same type.
    Spread(Expr),
    Field(String, Expr),
}
