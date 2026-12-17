use crate::slice_single_shift_binary_long;

// for the purposes of this crate, just pass the saturating quotient
fn zero_div_fn<T>(quo: T) -> T {
    quo
}

// marked unsafe just to match with what `compiler-builtins` ends up doing
unsafe fn u16_by_u16_div_rem(duo: u16, div: u16) -> (u16, u16) {
    (duo / div, duo % div)
}

unsafe fn u32_by_u32_div_rem(duo: u32, div: u32) -> (u32, u32) {
    (duo / div, duo % div)
}

#[cfg(any(not(feature = "asm"), not(target_arch = "x86")))]
unsafe fn u64_by_u32_div_rem(duo: u64, div: u32) -> (u32, u32) {
    let duo_hi = (duo >> 32) as u32;
    debug_assert!(duo_hi < div);
    ((duo / (div as u64)) as u32, (duo % (div as u64)) as u32)
}

/// Divides `duo` by `div` and returns a tuple of the quotient and the remainder.
///
/// # Safety
///
/// If the quotient does not fit in a `u32`, a floating point exception occurs.
/// If `div == 0`, then a division by zero exception occurs.
#[cfg(all(feature = "asm", target_arch = "x86"))]
unsafe fn u64_by_u32_div_rem(duo: u64, div: u32) -> (u32, u32) {
    let duo_lo = duo as u32;
    let duo_hi = (duo >> 32) as u32;
    debug_assert!(duo_hi < div);
    let quo: u32;
    let rem: u32;
    unsafe {
        // divides the combined registers edx:eax (`duo` is split into two 32 bit parts to do this)
        // by `div`. The quotient is stored in eax and the remainder in edx.
        core::arch::asm!(
            "div {0}",
            in(reg) div,
            inlateout("eax") duo_lo => quo,
            inlateout("edx") duo_hi => rem,
            options(pure, nomem, nostack)
        );
    }
    (quo, rem)
}

unsafe fn u64_by_u64_div_rem(duo: u64, div: u64) -> (u64, u64) {
    (duo / div, duo % div)
}

#[cfg(any(not(feature = "asm"), not(target_arch = "x86_64")))]
unsafe fn u128_by_u64_div_rem(duo: u128, div: u64) -> (u64, u64) {
    let duo_hi = (duo >> 64) as u64;
    debug_assert!(duo_hi < div);
    ((duo / (div as u128)) as u64, (duo % (div as u128)) as u64)
}

/// Divides `duo` by `div` and returns a tuple of the quotient and the remainder.
///
/// # Safety
///
/// If the quotient does not fit in a `u64`, a floating point exception occurs.
/// If `div == 0`, then a division by zero exception occurs.
#[cfg(all(feature = "asm", target_arch = "x86_64"))]
unsafe fn u128_by_u64_div_rem(duo: u128, div: u64) -> (u64, u64) {
    let duo_lo = duo as u64;
    let duo_hi = (duo >> 64) as u64;
    debug_assert!(duo_hi < div);
    let quo: u64;
    let rem: u64;
    unsafe {
        // divides the combined registers rdx:rax (`duo` is split into two 64 bit parts to do this)
        // by `div`. The quotient is stored in rax and the remainder in rdx.
        core::arch::asm!(
            "div {0}",
            in(reg) div,
            inlateout("rax") duo_lo => quo,
            inlateout("rdx") duo_hi => rem,
            options(pure, nomem, nostack)
        );
    }
    (quo, rem)
}

const USE_LZ: bool = {
    if cfg!(feature = "no_lz") {
        false
    } else if cfg!(target_arch = "arm") {
        if cfg!(target_feature = "thumb-mode") {
            // ARM thumb targets have CLZ instructions if the instruction set of ARMv6T2 is
            // supported. This is needed to successfully differentiate between targets like
            // `thumbv8.base` and `thumbv8.main`.
            cfg!(target_feature = "v6t2")
        } else {
            // Regular ARM targets have CLZ instructions if the ARMv5TE instruction set is
            // supported. Technically, ARMv5T was the first to have CLZ, but the "v5t" target
            // feature does not seem to work.
            cfg!(target_feature = "v5te")
        }
    } else if cfg!(target_arch = "xtensa") {
        //  NSAU instruction
        cfg!(target_feature = "nsa")
    } else if cfg!(any(target_arch = "sparc", target_arch = "sparc64")) {
        // LZD or LZCNT on SPARC only exists for the VIS 3 extension and later.

        // TODO this is an LLVM code generation feature that may be added in the future
        //cfg!(target_feature = "vis3")
        false
    } else if cfg!(any(target_arch = "riscv32", target_arch = "riscv64")) {
        // The 'Zbb' Basic Bit-Manipulation extension on RISC-V
        // determines if a CLZ assembly instruction exists
        cfg!(target_feature = "zbb")
    } else if cfg!(any(
        target_arch = "loongarch32",
        target_arch = "loongarch64"
    )) {
        // The '32s' 32-bit standard feature on LoongArch
        // determines if a CLZ assembly instruction exists
        cfg!(target_feature = "32s")
    } else if cfg!(any(
        target_arch = "avr",
        target_arch = "msp430",
        // LLVM does not use the 68020+ `BFFFO`
        target_arch = "m68k",
    )) {
        false
    } else {
        // The MIPS and eBPF cases are too weird to configure around if you
        // look into the details

        // Assume the ideal case by default.
        true
    }
};

impl_normalization_shift!(u8_normalization_shift, USE_LZ, u8,);
impl_normalization_shift!(u16_normalization_shift, USE_LZ, u16,);
impl_normalization_shift!(u32_normalization_shift, USE_LZ, u32,);
impl_normalization_shift!(u64_normalization_shift, USE_LZ, u64,);

// Note: one reason for the macros having a `$half_division:ident` instead of directly calling the
// `/` and `%` builtin operators is that allows using different algorithms for the half
// division instead of just the default.
//
// One result of benchmarking is that, when hardware division is not available and the u64 divisions
// require a `u32_div_rem_binary_long` half sized division, the fastest algorithm is the
// `u64_div_rem_delegate` algorithm. When the u128 sized divisions in turn use
// `u64_div_rem_delegate` as their half sized division, the fastest algorithm is
// `u128_div_rem_trifecta` (except if the hardware does not have a fast enough multiplier, in which
// case `u128_div_rem_delegate` should be used).

// Note: The overhead of the existing binary long division algorithm setup is high enough that
// faster algorithms for 8 bit and 16 bit divisions probably exist. However, the smallest division
// in `compiler-builtins` is 32 bits, so these cases are only left in for testing purposes.

// Inlining is only done on the signed function in order to encourage optimal branching if LLVM
// knows that one or both inputs cannot be negative. `inline(never)` is applied to the unsigned
// functions to prevent cases where LLVM will try to inline the unsigned division function an entire
// 4 times into the 4 branches of the signed function implementations. Inlining the unsigned
// division functions results in huge code bloat.

// 8 bit
impl_binary_long!(
    #[inline(never)]
    u8_div_rem_binary_long,
    zero_div_fn,
    u8_normalization_shift,
    u8,
    i8,
);
impl_signed!(
    // so that known signs can simplify the logic
    #[inline]
    i8_div_rem_binary_long,
    u8_div_rem_binary_long,
    zero_div_fn,
    u8,
    i8,
);

// 16 bit
impl_binary_long!(
    #[inline(never)]
    u16_div_rem_binary_long,
    zero_div_fn,
    u16_normalization_shift,
    u16,
    i16,
);

// 32 bit
impl_binary_long!(
    #[inline(never)]
    u32_div_rem_binary_long,
    zero_div_fn,
    u32_normalization_shift,
    u32,
    i32,
);
impl_single_shift_binary_long!(
    #[inline(never)]
    u32_div_rem_single_shift_binary_long,
    zero_div_fn,
    slice_single_shift_binary_long,
    u32,
);
impl_delegate!(
    #[inline(never)]
    u32_div_rem_delegate,
    zero_div_fn,
    u16_normalization_shift,
    u16_by_u16_div_rem,
    u8,
    u16,
    u32,
    i32,
);

// 64 bit
impl_binary_long!(
    #[inline(never)]
    u64_div_rem_binary_long,
    zero_div_fn,
    u64_normalization_shift,
    u64,
    i64,
);
impl_single_shift_binary_long!(
    #[inline(never)]
    u64_div_rem_single_shift_binary_long,
    zero_div_fn,
    slice_single_shift_binary_long,
    u64,
);
impl_delegate!(
    #[inline(never)]
    u64_div_rem_delegate,
    zero_div_fn,
    u32_normalization_shift,
    u32_by_u32_div_rem,
    u16,
    u32,
    u64,
    i64,
);
impl_trifecta!(
    #[inline(never)]
    u64_div_rem_trifecta,
    zero_div_fn,
    u32_by_u32_div_rem,
    u16,
    u32,
    u64,
);
impl_signed!(
    #[inline]
    i64_div_rem_trifecta,
    u64_div_rem_trifecta,
    zero_div_fn,
    u64,
    i64,
);

impl_asymmetric!(
    #[inline(never)]
    u64_div_rem_asymmetric,
    zero_div_fn,
    u32_by_u32_div_rem,
    u64_by_u32_div_rem,
    u16,
    u32,
    u64,
);

// 128 bit
// I would do `impl_single_shift_binary_long` but it is insanely slow to test
impl_delegate!(
    #[inline(never)]
    u128_div_rem_delegate,
    zero_div_fn,
    u64_normalization_shift,
    u64_by_u64_div_rem,
    u32,
    u64,
    u128,
    i128,
);
impl_signed!(
    #[inline]
    i128_div_rem_delegate,
    u128_div_rem_delegate,
    zero_div_fn,
    u128,
    i128,
);
impl_trifecta!(
    #[inline(never)]
    u128_div_rem_trifecta,
    zero_div_fn,
    u64_by_u64_div_rem,
    u32,
    u64,
    u128,
);
impl_asymmetric!(
    #[inline(never)]
    u128_div_rem_asymmetric,
    zero_div_fn,
    u64_by_u64_div_rem,
    u128_by_u64_div_rem,
    u32,
    u64,
    u128,
);

mod inline {
    use super::*;

    // Demonstrate inlining to eliminate unused instructions for quotient-only computation
    impl_asymmetric!(
        #[inline(always)]
        u128_div_rem_asymmetric_inline,
        zero_div_fn,
        u64_by_u64_div_rem,
        u128_by_u64_div_rem,
        u32,
        u64,
        u128,
    );

    /// Returns the quotient of `duo` divided by `div`
    pub fn u128_div_asymmetric(duo: u128, div: u128) -> u128 {
        u128_div_rem_asymmetric_inline(duo, div).0
    }
}

pub use inline::u128_div_asymmetric;
