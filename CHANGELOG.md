# Changelog

## 0.5.0

1. Specified the minimum supported Rust version (`rust-version`) as `1.90`.
1. Updated `numtest` dev dependency from `0.5.0` to `0.9.0`.
1. Improved the accuracy of `asec`, `acsc`, `asech`, and `acoth` (and `asecd` and `acscd`) for arguments near ±1.
1. Changed `cot` (and `cotd`) to be computed as `cos / sin` instead of `1 / tan`.
1. Added round trip tests for all inverse methods.

## 0.4.0 

1. Enabled stricter lints.
1. Updated `numtest` dev dependency from `0.4.1` to `0.5.0`.

## 0.3.1

1. Updated `numtest` dev dependency from `0.4.0` to `0.4.1`.

## 0.3.0

1. Updated `numtest` dev dependency from `0.3.1` to `0.4.0`.

## 0.2.1

1. Updated `numtest` dev dependency from `0.3.0` to `0.3.1`.

## 0.2.0

1. Updated `rust` version to 2024.

## 0.1.4

1. Updated `numtest` dev dependency from `0.1.6` to `0.2.2`.

## 0.1.3

1. Added four-quadrant inverse tangent functions (in radians and degrees).

## 0.1.2

1. Added hyperbolic and inverse hyperbolic functions.

## 0.1.1

1. Added `deg2rad` and `rad2deg` methods to `Trig` trait.
1. Added versions of all trigonometric functions in degrees (e.g. `sind`, `asind`) to the `Trig` trait.

## 0.1.0

1. Initial implementation of the `Trig` trait for `f32`s and `f64`s.