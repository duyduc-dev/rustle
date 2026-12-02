//! `Math` functions as V8 computes them. V8 uses fdlibm 5.3, while Rust's `libm`
//! has FreeBSD's newer versions of some, which differ in the last digit. JS
//! programs print and compare these, so the same steps are taken here. `tan`,
//! `exp`, `log2`, `expm1`, `atan`, `asin` and `acos` are the same in both and
//! stay with Rust's own.
//!
//! Original code: Copyright (C) 1993 by Sun Microsystems, Inc. All rights
//! reserved. Permission to use, copy, modify, and distribute this software is
//! freely granted, provided that this notice is preserved.

// The constants are the digits fdlibm publishes; vendored code keeps its style.
#![allow(clippy::excessive_precision, clippy::approx_constant)]
#![allow(
    clippy::needless_late_init,
    clippy::needless_ifs,
    clippy::assign_op_pattern
)]
#![allow(clippy::explicit_counter_loop)]

// Indexing and division as the vendored code writes them, with the checks on.
macro_rules! i {
    ($array:expr, $index:expr) => {
        *$array.get($index).unwrap()
    };
    ($array:expr, $index:expr, = , $rhs:expr) => {
        *$array.get_mut($index).unwrap() = $rhs;
    };
    ($array:expr, $index:expr, -= , $rhs:expr) => {
        *$array.get_mut($index).unwrap() -= $rhs;
    };
    ($array:expr, $index:expr, += , $rhs:expr) => {
        *$array.get_mut($index).unwrap() += $rhs;
    };
    ($array:expr, $index:expr, &= , $rhs:expr) => {
        *$array.get_mut($index).unwrap() &= $rhs;
    };
    ($array:expr, $index:expr, == , $rhs:expr) => {
        *$array.get_mut($index).unwrap() == $rhs
    };
}

macro_rules! div {
    ($a:expr, $b:expr) => {
        $a / $b
    };
}

mod cbrt;
mod exp;
mod expm1;
mod hyperbolic;
mod hypot;
mod logs;
mod rem_pio2;
mod rem_pio2_large;
mod sin_cos;

pub use cbrt::cbrt;
pub use exp::exp;
pub use expm1::expm1;
pub use hyperbolic::{cosh, sinh, tanh};
pub use hypot::hypot;
pub use logs::{log, log1p, log10};
pub use sin_cos::{cos, sin};

/// The upper 32 bits of `x`.
pub(super) fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}

/// The lower 32 bits of `x`.
pub(super) fn low(x: f64) -> u32 {
    x.to_bits() as u32
}

/// `x` with its upper 32 bits replaced.
pub(super) fn with_high(x: f64, high: i32) -> f64 {
    f64::from_bits((u64::from(high as u32) << 32) | (x.to_bits() & 0xffff_ffff))
}

/// `x * 2**n`, as in C.
pub(super) fn scalbn(mut x: f64, mut n: i32) -> f64 {
    let big = f64::from_bits(0x7fe0_0000_0000_0000); // 2**1023
    let small = f64::from_bits(0x0010_0000_0000_0000) * f64::from_bits(0x4340_0000_0000_0000);
    if n > 1023 {
        x *= big;
        n -= 1023;
        if n > 1023 {
            x *= big;
            n -= 1023;
            n = n.min(1023);
        }
    } else if n < -1022 {
        x *= small;
        n += 1022 - 53;
        if n < -1022 {
            x *= small;
            n += 1022 - 53;
            n = n.max(-1022);
        }
    }
    x * f64::from_bits(((0x3ff + n) as u64) << 52)
}
