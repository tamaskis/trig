//! Round trip tests for every inverse method, for both `f32` and `f64`.

use numtest::*;
use trig::Trig;

/// Number of sample points per round trip.
const N: u8 = 100;

/// Generate the round trip tests for a floating-point type.
///
/// # Arguments
///
/// * `$t` - Floating-point type (also used as the name of the generated module).
/// * `$tol` - Absolute tolerance for values of order 1 (radians and hyperbolic arguments).
/// * `$tol_deg` - Absolute tolerance for angles in degrees.
macro_rules! round_trip_tests {
    ($t:ident, $tol:expr, $tol_deg:expr) => {
        mod $t {
            use super::*;

            /// Assert that `inverse(forward(x)) == x` at evenly spaced points on `[lo, hi]`.
            fn check(
                forward: fn(&$t) -> $t,
                inverse: fn(&$t) -> $t,
                intervals: &[($t, $t)],
                tol: $t,
            ) {
                for &(lo, hi) in intervals {
                    for i in 0..=N {
                        let x = lo + (hi - lo) * <$t>::from(i) / <$t>::from(N);
                        assert_equal_to_atol!(inverse(&forward(&x)), x, tol);
                    }
                }
            }

            // Intervals lie within the range of each inverse. They stay clear of poles, and of points
            // where the forward function is flat (there, the round trip itself is ill-conditioned).

            #[test]
            fn asin() {
                check(Trig::sin, Trig::asin, &[(-1.4, 1.4)], $tol);
            }

            #[test]
            fn acos() {
                check(Trig::cos, Trig::acos, &[(0.2, 2.9)], $tol);
            }

            #[test]
            fn atan() {
                check(Trig::tan, Trig::atan, &[(-1.5, 1.5)], $tol);
            }

            #[test]
            fn acsc() {
                check(Trig::csc, Trig::acsc, &[(-1.4, -0.1), (0.1, 1.4)], $tol);
            }

            #[test]
            fn asec() {
                check(Trig::sec, Trig::asec, &[(0.2, 1.5), (1.6, 2.9)], $tol);
            }

            #[test]
            fn acot() {
                check(Trig::cot, Trig::acot, &[(-1.5, -0.1), (0.1, 1.5)], $tol);
            }

            #[test]
            fn asind() {
                check(Trig::sind, Trig::asind, &[(-80.0, 80.0)], $tol_deg);
            }

            #[test]
            fn acosd() {
                check(Trig::cosd, Trig::acosd, &[(10.0, 170.0)], $tol_deg);
            }

            #[test]
            fn atand() {
                check(Trig::tand, Trig::atand, &[(-89.0, 89.0)], $tol_deg);
            }

            #[test]
            fn acscd() {
                let intervals = [(-80.0, -5.0), (5.0, 80.0)];
                check(Trig::cscd, Trig::acscd, &intervals, $tol_deg);
            }

            #[test]
            fn asecd() {
                let intervals = [(10.0, 89.0), (91.0, 170.0)];
                check(Trig::secd, Trig::asecd, &intervals, $tol_deg);
            }

            #[test]
            fn acotd() {
                let intervals = [(-89.0, -5.0), (5.0, 89.0)];
                check(Trig::cotd, Trig::acotd, &intervals, $tol_deg);
            }

            #[test]
            fn atan2() {
                for i in 0..=N {
                    let angle = -3.1 + 6.2 * <$t>::from(i) / <$t>::from(N);
                    let (y, x) = (2.0 * Trig::sin(&angle), 2.0 * Trig::cos(&angle));
                    assert_equal_to_atol!(Trig::atan2(&y, &x), angle, $tol);
                }
            }

            #[test]
            fn atan2d() {
                for i in 0..=N {
                    let angle = -179.0 + 358.0 * <$t>::from(i) / <$t>::from(N);
                    let (y, x) = (2.0 * angle.sind(), 2.0 * angle.cosd());
                    assert_equal_to_atol!(y.atan2d(&x), angle, $tol_deg);
                }
            }

            #[test]
            fn deg2rad_rad2deg() {
                check(Trig::deg2rad, Trig::rad2deg, &[(-360.0, 360.0)], $tol_deg);
                check(Trig::rad2deg, Trig::deg2rad, &[(-6.0, 6.0)], $tol);
            }

            #[test]
            fn asinh() {
                check(Trig::sinh, Trig::asinh, &[(-5.0, 5.0)], $tol);
            }

            #[test]
            fn acosh() {
                check(Trig::cosh, Trig::acosh, &[(0.2, 5.0)], $tol);
            }

            #[test]
            fn atanh() {
                check(Trig::tanh, Trig::atanh, &[(-1.5, 1.5)], $tol);
            }

            #[test]
            fn acsch() {
                check(Trig::csch, Trig::acsch, &[(-5.0, -0.1), (0.1, 5.0)], $tol);
            }

            #[test]
            fn asech() {
                check(Trig::sech, Trig::asech, &[(0.2, 5.0)], $tol);
            }

            #[test]
            fn acoth() {
                check(Trig::coth, Trig::acoth, &[(-1.5, -0.1), (0.1, 1.5)], $tol);
            }
        }
    };
}

// Execute the round trip tests for `f32`.
round_trip_tests!(f32, 2e-6, 1e-4);

// Execute the round trip tests for `f64`.
round_trip_tests!(f64, 4e-15, 2e-13);
