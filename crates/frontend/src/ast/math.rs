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
            _ => return None,
        })
    }

    /// The constant of `Math` with this name.
    pub fn constant(name: &str) -> Option<MathFn> {
        match name {
            "PI" => Some(MathFn::Pi),
            "E" => Some(MathFn::E),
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
        }
    }
}
