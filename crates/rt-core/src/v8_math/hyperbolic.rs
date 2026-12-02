//! `Math.sinh`, `Math.cosh` and `Math.tanh`: fdlibm 5.3's versions, built on
//! `exp` and `expm1`, which Rust computes as V8 does.

use super::{exp, expm1, high};

const OVERFLOW: f64 = 710.4758600739439;

/// `Math.sinh(x)`
pub fn sinh(x: f64) -> f64 {
    const TWO_M28: f64 = 3.725290298461914e-9;
    const LOG_MAXD: f64 = 709.7822265625;
    let h = if x < 0.0 { -0.5 } else { 0.5 };
    let ax = x.abs();
    if ax < 22.0 {
        if ax < TWO_M28 {
            return x;
        }
        let t = expm1(ax);
        if ax < 1.0 {
            return h * (2.0 * t - t * t / (t + 1.0));
        }
        return h * (t + t / (t + 1.0));
    }
    if ax < LOG_MAXD {
        return h * exp(ax);
    }
    if ax <= OVERFLOW {
        let w = exp(0.5 * ax);
        let t = h * w;
        return t * w;
    }
    // Overflow, or infinity, or `NaN`.
    x * 1.0e307
}

/// `Math.cosh(x)`
pub fn cosh(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    // |x| in [0, 0.5 * log(2)]: 1 + expm1(|x|)^2 / (2 * exp(|x|))
    if ix < 0x3fd6_2e43 {
        let t = expm1(x.abs());
        let w = 1.0 + t;
        if ix < 0x3c80_0000 {
            return w;
        }
        return 1.0 + (t * t) / (w + w);
    }
    // |x| in [0.5 * log(2), 22]: (exp(|x|) + 1 / exp(|x|)) / 2
    if ix < 0x4036_0000 {
        let t = exp(x.abs());
        return 0.5 * t + 0.5 / t;
    }
    // |x| in [22, log(maxdouble)]: exp(|x|) / 2
    if ix < 0x4086_2e42 {
        return 0.5 * exp(x.abs());
    }
    if x.abs() <= OVERFLOW {
        let w = exp(0.5 * x.abs());
        let t = 0.5 * w;
        return t * w;
    }
    // Infinity or `NaN`.
    if ix >= 0x7ff0_0000 {
        return x * x;
    }
    f64::INFINITY
}

/// `Math.tanh(x)`
pub fn tanh(x: f64) -> f64 {
    let jx = high(x);
    let ix = jx & 0x7fff_ffff;
    if ix >= 0x7ff0_0000 {
        return if jx >= 0 {
            1.0 / x + 1.0
        } else {
            1.0 / x - 1.0
        };
    }
    let z;
    if ix < 0x4036_0000 {
        // |x| < 22
        if ix < 0x3e30_0000 {
            // |x| < 2**-28
            return x;
        }
        if ix >= 0x3ff0_0000 {
            // |x| >= 1
            let t = expm1(2.0 * x.abs());
            z = 1.0 - 2.0 / (t + 2.0);
        } else {
            let t = expm1(-2.0 * x.abs());
            z = -t / (t + 2.0);
        }
    } else {
        z = 1.0;
    }
    if jx >= 0 { z } else { -z }
}
