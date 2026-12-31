//! Deterministic floating-point math.
//!
//! Basic IEEE-754 arithmetic (`+ - * /`, `sqrt`) gives identical results everywhere, but `sin`, `cos`,
//! `atan2`, `exp` and friends come from the platform's C library, and those differ in the last bits
//! between operating systems. A one-ulp difference can move a stitch across a 0.1 mm rounding boundary
//! and change a machine file. Every transcendental function in StitchCraft therefore goes through this
//! module, which uses the pure-Rust `libm` crate on every target. `clippy.toml` forbids the `f64`
//! methods elsewhere (`docs/src/design/determinism.md`).

use std::ops::RangeInclusive;

/// Sine of `x` radians.
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Cosine of `x` radians.
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Sine and cosine of `x` radians, computed together.
pub fn sin_cos(x: f64) -> (f64, f64) {
    libm::sincos(x)
}

/// Tangent of `x` radians.
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arccosine of `x`, in radians, for `x` in [-1, 1].
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Four-quadrant arctangent of `y / x`, in radians.
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// `sqrt(x² + y²)` without intermediate overflow.
///
/// **The usual lengths are worked out here,** with `f64::sqrt`, which IEEE 754 rounds correctly and every processor has. `libm` works a square root out
/// step by step where it can't name the instruction, as in WebAssembly, and there a fifth of what drawing a word costs went into the distances
/// between points. The sum under the root is `libm`'s to the last bit, so the result is too, and a test compares them. Numbers outside `USUAL` go to `libm`.
pub fn hypot(x: f64, y: f64) -> f64 {
    let (x, y) = (x.abs(), y.abs());
    let (long, short) = if x < y { (y, x) } else { (x, y) };
    if !(USUAL.contains(&short) && USUAL.contains(&long)) {
        return libm::hypot(x, y);
    }
    let ([long, long_off], [short, short_off]) = (squared(long), squared(short));
    (short_off + long_off + short + long).sqrt()
}

/// The least and the most of the numbers [`hypot`] squares itself: neither square nor what is lost of it comes near the ends of what a number holds,
/// and the smaller is never so much smaller than the larger that `libm` leaves its square out.
const USUAL: RangeInclusive<f64> = 1e-9..=1e9;

/// The square of `x`, and what rounding it lost, exactly, by splitting `x` in 2 halves of 26 bits (T. J. Dekker, 1971).
fn squared(x: f64) -> [f64; 2] {
    let shifted = x * 134_217_729.0;
    let high = x - shifted + shifted;
    let low = x - high;
    let square = x * x;
    [square, high * high - square + 2.0 * high * low + low * low]
}

/// `e` raised to the power `x`.
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// `x` raised to the power `y`.
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// Cube root of `x`.
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

/// Converts degrees to radians.
pub fn to_radians(degrees: f64) -> f64 {
    degrees * (core::f64::consts::PI / 180.0)
}

/// Converts radians to degrees.
pub fn to_degrees(radians: f64) -> f64 {
    radians * (180.0 / core::f64::consts::PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference bits recorded from `libm`. If a dependency upgrade changes any of them, every machine
    /// file and golden image could change: this test makes that a deliberate, reviewed decision.
    #[test]
    fn a_length_worked_out_here_is_libm_s_to_the_last_bit() {
        let mut random = crate::rng::SplitMix64::for_element("lengths", None);
        let mut number = || {
            let size = random.next_in(-31.0, 31.0);
            libm::exp2(size) * random.next_in(-1.0, 1.0)
        };
        for _ in 0..200_000 {
            let (x, y) = (number(), number());
            assert_eq!(hypot(x, y).to_bits(), libm::hypot(x, y).to_bits(), "{x:e} and {y:e}");
        }
        let edges = [0.0, -0.0, 1e-9, 9.99e-10, 1.0, 1e9, 1.01e9, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY, f64::NEG_INFINITY];
        for (x, y) in edges.iter().flat_map(|x| edges.map(|y| (*x, y))) {
            assert_eq!(hypot(x, y).to_bits(), libm::hypot(x, y).to_bits(), "{x:e} and {y:e}");
        }
        assert!(hypot(f64::NAN, 1.0).is_nan());
    }

    #[test]
    fn results_are_frozen_bit_for_bit() {
        let cases: [(&str, f64, u64); 9] = [
            ("sin(1)", sin(1.0), 0x3FEA_ED54_8F09_0CEE),
            ("cos(1)", cos(1.0), 0x3FE1_4A28_0FB5_068C),
            ("tan(0.5)", tan(0.5), 0x3FE1_7B4F_5BF3_474A),
            ("atan2(1,2)", atan2(1.0, 2.0), 0x3FDD_AC67_0561_BB4F),
            ("hypot(3,4)", hypot(3.0, 4.0), 0x4014_0000_0000_0000),
            ("exp(1)", exp(1.0), 0x4005_BF0A_8B14_576A),
            ("pow(0.5,2.4)", pow(0.5, 2.4), 0x3FC8_4060_03B2_AE5D),
            ("cbrt(2)", cbrt(2.0), 0x3FF4_28A2_F98D_728B),
            ("acos(0.3)", acos(0.3), 0x3FF4_41F5_ECBE_EF59),
        ];
        for (name, value, bits) in cases {
            assert_eq!(value.to_bits(), bits, "{name} = {value:e} changed: {:#018X}", value.to_bits());
        }
    }

    #[test]
    fn sin_cos_matches_the_separate_functions() {
        for x in [-3.0, -0.25, 0.0, 0.7, 2.0, 100.0] {
            assert_eq!(sin_cos(x), (sin(x), cos(x)));
        }
    }

    #[test]
    fn degree_conversions_round_trip() {
        for d in [-180.0, -45.0, 0.0, 30.0, 90.0, 359.0] {
            assert!((to_degrees(to_radians(d)) - d).abs() < 1e-12);
        }
    }
}
