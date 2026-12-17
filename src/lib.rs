//! See the README.md .
//!
//! Note: The division functions, as implemented in this crate when using the "implement" feature,
//! use the saturating approach to division-by-zero instead of panicking. Negative signed dividends
//! result in the minimum numeric value as the quotient, 0 divided by 0 results in 0, and all other
//! cases result in the maximum numeric value of the type. The dividend is returned as the
//! remainder.

// NOTE: ranges (like `0..=x`) should not be used in the algorithms of this library, since they can
// generate references to `memcpy` in unoptimized code. this code is intended to be used by
// `compiler-builtins` which cannot use `memcpy`.

#![cfg_attr(not(feature = "std"), no_std)]

#[macro_use]
mod test;

#[macro_use]
mod signed;

#[macro_use]
mod norm_shift;

#[macro_use]
mod binary_long;
pub use binary_long::slice_single_shift_binary_long;

#[macro_use]
mod delegate;

#[macro_use]
mod trifecta;

#[macro_use]
mod asymmetric;

#[cfg(feature = "implement")]
mod implement;
#[cfg(feature = "implement")]
pub use implement::*;
