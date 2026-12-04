//! What `Math` offers.

/// A function or constant of `Math`, or the `**` operator, which is the same as
/// `Math.pow`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MathFn {
    Abs,
    Min,
    Max,
    Floor,
    Ceil,
    Round,
    Trunc,
    Sign,
    Sqrt,
    Pow,
    /// `a ** b`
    Power,
    Exp,
    Log,
    Log10,
    Sin,
    Cos,
    Tan,
    Atan2,
    Random,
    /// `Date.now()`
    DateNow,
    /// `performance.now()`
    PerformanceNow,
    /// The constant `Math.PI`.
    Pi,
    /// The constant `Math.E`.
    E,
    /// The constant `Math.LN2`.
    Ln2,
    /// The constant `Math.LN10`.
    Ln10,
    /// The constant `Math.LOG2E`.
    Log2e,
    /// The constant `Math.LOG10E`.
    Log10e,
    /// The constant `Math.SQRT2`.
    Sqrt2,
    /// The constant `Math.SQRT1_2`.
    Sqrt1Half,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Cbrt,
    Log2,
    Log1p,
    Expm1,
    Hypot,
    Fround,
    Clz32,
    Imul,
}

impl MathFn {
    /// The function of `Math` with this name.
    pub fn function(name: &str) -> Option<MathFn> {
        use MathFn::*;
        Some(match name {
            "abs" => Abs,
            "min" => Min,
            "max" => Max,
            "floor" => Floor,
            "ceil" => Ceil,
            "round" => Round,
            "trunc" => Trunc,
            "sign" => Sign,
            "sqrt" => Sqrt,
            "pow" => Pow,
            "exp" => Exp,
            "log" => Log,
            "log10" => Log10,
            "sin" => Sin,
            "cos" => Cos,
            "tan" => Tan,
            "atan2" => Atan2,
            "random" => Random,
            "asin" => Asin,
            "acos" => Acos,
            "atan" => Atan,
            "sinh" => Sinh,
            "cosh" => Cosh,
            "tanh" => Tanh,
            "cbrt" => Cbrt,
            "log2" => Log2,
            "log1p" => Log1p,
            "expm1" => Expm1,
            "hypot" => Hypot,
            "fround" => Fround,
            "clz32" => Clz32,
            "imul" => Imul,
            _ => return None,
        })
    }

    /// The constant of `Math` with this name.
    pub fn constant(name: &str) -> Option<MathFn> {
        match name {
            "PI" => Some(MathFn::Pi),
            "E" => Some(MathFn::E),
            "LN2" => Some(MathFn::Ln2),
            "LN10" => Some(MathFn::Ln10),
            "LOG2E" => Some(MathFn::Log2e),
            "LOG10E" => Some(MathFn::Log10e),
            "SQRT2" => Some(MathFn::Sqrt2),
            "SQRT1_2" => Some(MathFn::Sqrt1Half),
            _ => None,
        }
    }

    /// How error messages name it.
    pub fn name(self) -> &'static str {
        use MathFn::*;
        match self {
            Abs => "Math.abs",
            Min => "Math.min",
            Max => "Math.max",
            Floor => "Math.floor",
            Ceil => "Math.ceil",
            Round => "Math.round",
            Trunc => "Math.trunc",
            Sign => "Math.sign",
            Sqrt => "Math.sqrt",
            Pow => "Math.pow",
            Power => "**",
            Exp => "Math.exp",
            Log => "Math.log",
            Log10 => "Math.log10",
            Sin => "Math.sin",
            Cos => "Math.cos",
            Tan => "Math.tan",
            Atan2 => "Math.atan2",
            Random => "Math.random",
            DateNow => "Date.now",
            PerformanceNow => "performance.now",
            Pi => "Math.PI",
            E => "Math.E",
            Ln2 => "Math.LN2",
            Ln10 => "Math.LN10",
            Log2e => "Math.LOG2E",
            Log10e => "Math.LOG10E",
            Sqrt2 => "Math.SQRT2",
            Sqrt1Half => "Math.SQRT1_2",
            Asin => "Math.asin",
            Acos => "Math.acos",
            Atan => "Math.atan",
            Sinh => "Math.sinh",
            Cosh => "Math.cosh",
            Tanh => "Math.tanh",
            Cbrt => "Math.cbrt",
            Log2 => "Math.log2",
            Log1p => "Math.log1p",
            Expm1 => "Math.expm1",
            Hypot => "Math.hypot",
            Fround => "Math.fround",
            Clz32 => "Math.clz32",
            Imul => "Math.imul",
        }
    }
}
