//! What `Number` offers, with the global functions about numbers.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumberFn {
    /// `Number(value)`
    Convert,
    ParseInt,
    ParseFloat,
    /// `isNaN` and `Number.isNaN`, which agree on numbers.
    IsNaN,
    IsFinite,
    IsInteger,
    IsSafeInteger,
    MaxSafeInteger,
    MinSafeInteger,
    Epsilon,
    MaxValue,
    MinValue,
    NotANumber,
    PositiveInfinity,
    NegativeInfinity,
    /// `value.toFixed(digits)`, which only the checker produces.
    ToFixed,
    /// `n.toLocaleString(locale?)`, formatted by the host.
    ToLocale,
    /// `value.toString(radix)`, which only the checker produces.
    ToRadix,
    /// `value.toExponential(digits)` and `value.toPrecision(digits)`.
    ToExponential,
    ToPrecision,
    /// `new Array(n).fill(value)`: the frontend makes it from the length and the value.
    Filled,
    /// The whole numbers from 0 up to the argument, as a list: the frontend
    /// makes it for `Array.from({ length: n }, ...)`.
    Range,
    /// `String.fromCharCode(codes)`
    FromCharCode,
    /// `encodeURIComponent(text)` and the like, which the host answers.
    EncodeUriComponent,
    DecodeUriComponent,
    EncodeUri,
    DecodeUri,
}

impl NumberFn {
    /// A function called by itself, such as `parseInt`.
    pub fn global(name: &str) -> Option<NumberFn> {
        use NumberFn::*;
        Some(match name {
            "Number" => Convert,
            "parseInt" => ParseInt,
            "parseFloat" => ParseFloat,
            "isNaN" => IsNaN,
            "isFinite" => IsFinite,
            "encodeURIComponent" => EncodeUriComponent,
            "decodeURIComponent" => DecodeUriComponent,
            "encodeURI" => EncodeUri,
            "decodeURI" => DecodeUri,
            _ => return None,
        })
    }

    /// Can this call throw (a `URIError` for a malformed text)?
    pub fn may_throw(self) -> bool {
        matches!(
            self,
            NumberFn::DecodeUriComponent
                | NumberFn::DecodeUri
                | NumberFn::EncodeUriComponent
                | NumberFn::EncodeUri
        )
    }

    /// `Number.name(...)`
    pub fn function(name: &str) -> Option<NumberFn> {
        use NumberFn::*;
        Some(match name {
            "parseInt" => ParseInt,
            "parseFloat" => ParseFloat,
            "isNaN" => IsNaN,
            "isFinite" => IsFinite,
            "isInteger" => IsInteger,
            "isSafeInteger" => IsSafeInteger,
            _ => return None,
        })
    }

    /// `Number.NAME`
    pub fn constant(name: &str) -> Option<NumberFn> {
        use NumberFn::*;
        Some(match name {
            "MAX_SAFE_INTEGER" => MaxSafeInteger,
            "MIN_SAFE_INTEGER" => MinSafeInteger,
            "EPSILON" => Epsilon,
            "MAX_VALUE" => MaxValue,
            "MIN_VALUE" => MinValue,
            "NaN" => NotANumber,
            "POSITIVE_INFINITY" => PositiveInfinity,
            "NEGATIVE_INFINITY" => NegativeInfinity,
            _ => return None,
        })
    }

    /// The name used in messages.
    pub fn name(self) -> &'static str {
        use NumberFn::*;
        match self {
            Convert => "Number",
            ParseInt => "parseInt",
            ParseFloat => "parseFloat",
            IsNaN => "isNaN",
            IsFinite => "isFinite",
            IsInteger => "Number.isInteger",
            IsSafeInteger => "Number.isSafeInteger",
            MaxSafeInteger => "Number.MAX_SAFE_INTEGER",
            MinSafeInteger => "Number.MIN_SAFE_INTEGER",
            Epsilon => "Number.EPSILON",
            MaxValue => "Number.MAX_VALUE",
            MinValue => "Number.MIN_VALUE",
            NotANumber => "NaN",
            PositiveInfinity => "Number.POSITIVE_INFINITY",
            NegativeInfinity => "Number.NEGATIVE_INFINITY",
            ToFixed => "toFixed",
            ToLocale => "toLocaleString",
            ToRadix => "toString",
            ToExponential => "toExponential",
            ToPrecision => "toPrecision",
            Filled => "fill",
            Range => "Array.from",
            FromCharCode => "String.fromCharCode",
            EncodeUriComponent => "encodeURIComponent",
            DecodeUriComponent => "decodeURIComponent",
            EncodeUri => "encodeURI",
            DecodeUri => "decodeURI",
        }
    }
}
