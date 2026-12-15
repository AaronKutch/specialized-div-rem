# Specialized Division and Remainder Algorithms

This crate is not intended for direct use, but for use in parts of compilers (such as
`compiler-builtins`), so that all division code can benefit. However, this crate might find use
for cases where control over inlining is needed (e.g. see the `u128_div_asymmetric` function which
uses inlining to remove instructions only needed for calculating the remainder).

This crate provides the algorithms, tests, and benchmarks for four different division functions:

- The `_binary_long` functions for CPUs without hardware dividers
- The `_delegate` functions similar to `_binary_long`, but with calls to smaller divisions if
  possible
- The `_trifecta` functions designed for dividing integers larger than the largest hardware division
  a CPU supports. These become efficient for 128 bit divisions, for both CPUs with and without
  hardware dividers. Note that this function depends upon fast multipliers, such that `_delegate` can
  outperform this function even with hardware dividers in some cases.
- The `_asymmetric` functions similar to the `_trifecta` functions, except optimized for CPUs with
  an asymmetric sized hardware division function such as x86_64's division instruction

Without any default features on, this crate is in `no_std` mode and only exports macros. When the
`implement` and `std` flags are on, this crate uses its macros to implement a wide arrangement of
division functions for usage in tests and benchmarks. Note that setting the `asm` feature flag
is absolutely required for `_asymmetric` to work efficiently.

Most division algorithms end up doing most of the work to get both the quotient and remainder, which
is why these functions return both (and the compiler can inline and optimize away unused results and
calculations).

On naming conventions:
All `_div` functions should really be named `_quo` (quotient) functions, and it would stop the name
collision with `div` for divisor, but to keep consistency with `std` it is kept as `_div`.
`duo` is named as such to avoid the collision between the "div" in dividend and divisor, and because
in many algorithms it is kept around and subtracted from inside division functions until it becomes
the remainder (so it works as both the dividend and the remainder).

## Benchmarks

When running `cargo bench` on this library with default features, it runs division operations on
random numbers masked to benchmark different ranges of dividends and divisors.

The names of the benchmarks specify 3 things:

    - the type of integer being operated on
    - the size of the numbers being entered (specifically, how many lower bits of the random integer
      are being kept)
    - the kind of algorithm. Whatever Rust's `/` and `%` operators are using is benchmarked by
      the `_std` benches.

For example, the `u128_div_rem_96_70_asymmetric` benchmark tests how long it takes to find the
quotients and remainders of u128 random integers with the top 128 - 96 = 32 bits zeroed, divided
by a u128 random integer with the top 128 - 70 = 58 bits zeroed, using the asymmetric algorithm.

Benchmark from Rustup 1.102.0-nightly (064405c5f 2026-12-02) on an Intel i7-13700H
```text
test i128_div_rem_96_32_asymmetric   ... bench:          24.06 ns/iter (+/- 1.14)
test i128_div_rem_96_32_delegate     ... bench:          83.42 ns/iter (+/- 1.89)
test i128_div_rem_96_32_std          ... bench:          25.07 ns/iter (+/- 1.11)
test i128_div_rem_96_32_trifecta     ... bench:          25.75 ns/iter (+/- 1.58)
test u128_div_128_64_asymmetric      ... bench:          15.88 ns/iter (+/- 0.52)
test u128_div_rem_120_120_asymmetric ... bench:          16.71 ns/iter (+/- 0.64)
test u128_div_rem_120_120_delegate   ... bench:          21.55 ns/iter (+/- 0.58)
test u128_div_rem_120_120_std        ... bench:          15.92 ns/iter (+/- 1.26)
test u128_div_rem_120_120_trifecta   ... bench:          20.94 ns/iter (+/- 1.08)
test u128_div_rem_128_64_asymmetric  ... bench:          17.20 ns/iter (+/- 0.45)
test u128_div_rem_128_64_delegate    ... bench:         251.69 ns/iter (+/- 2.37)
test u128_div_rem_128_64_std         ... bench:          16.43 ns/iter (+/- 2.37)
test u128_div_rem_128_64_trifecta    ... bench:          39.02 ns/iter (+/- 0.98)
test u128_div_rem_128_8_asymmetric   ... bench:          15.90 ns/iter (+/- 0.22)
test u128_div_rem_128_8_delegate     ... bench:          17.48 ns/iter (+/- 1.04)
test u128_div_rem_128_8_std          ... bench:          14.72 ns/iter (+/- 0.29)
test u128_div_rem_128_8_trifecta     ... bench:          18.29 ns/iter (+/- 2.02)
test u128_div_rem_128_96_asymmetric  ... bench:          16.81 ns/iter (+/- 0.72)
test u128_div_rem_128_96_delegate    ... bench:         135.53 ns/iter (+/- 1.93)
test u128_div_rem_128_96_std         ... bench:          15.78 ns/iter (+/- 2.25)
test u128_div_rem_128_96_trifecta    ... bench:          28.89 ns/iter (+/- 1.04)
test u128_div_rem_96_32_asymmetric   ... bench:          17.13 ns/iter (+/- 0.38)
test u128_div_rem_96_32_delegate     ... bench:          75.11 ns/iter (+/- 1.90)
test u128_div_rem_96_32_std          ... bench:          16.35 ns/iter (+/- 0.36)
test u128_div_rem_96_32_trifecta     ... bench:          17.83 ns/iter (+/- 2.29)
test u128_div_rem_96_70_asymmetric   ... bench:          16.74 ns/iter (+/- 0.53)
test u128_div_rem_96_70_delegate     ... bench:         112.89 ns/iter (+/- 2.42)
test u128_div_rem_96_70_std          ... bench:          15.83 ns/iter (+/- 1.81)
test u128_div_rem_96_70_trifecta     ... bench:          18.44 ns/iter (+/- 1.22)
```
(the rest of the benchmarks are not included here, because the 64 bit hardware divisions are always
faster than the algorithms)

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
</sub>
