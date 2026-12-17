use rand::random;

#[rustfmt::skip]
use specialized_div_rem::{
    test,
    u8_div_rem_binary_long,
    u16_div_rem_binary_long,
    u32_div_rem_binary_long,
    u32_div_rem_single_shift_binary_long,
    u32_div_rem_delegate,
    u64_div_rem_binary_long,
    u64_div_rem_single_shift_binary_long,
    u64_div_rem_delegate,
    u64_div_rem_trifecta,
    u64_div_rem_asymmetric,
    u128_div_rem_delegate,
    u128_div_rem_trifecta,
    u128_div_rem_asymmetric,
    u128_div_asymmetric,
    i128_div_rem_delegate,
    i64_div_rem_trifecta,
    i8_div_rem_binary_long
};

test!(
    u8,
    i8,
    div_rem_binary_long_8,
    u8_div_rem_binary_long,
    i8_div_rem_binary_long;
);
test!(
    u16,
    i16,
    div_rem_binary_long_16,
    u16_div_rem_binary_long;
);
test!(
    u32,
    i32,
    div_rem_binary_long_32,
    u32_div_rem_binary_long;
    div_rem_single_shift_binary_long_32,
    u32_div_rem_single_shift_binary_long;
    div_rem_delegate_32,
    u32_div_rem_delegate;
);
test!(
    u64,
    i64,
    div_rem_binary_long_64,
    u64_div_rem_binary_long;
    div_rem_single_shift_binary_long_64,
    u64_div_rem_single_shift_binary_long;
    div_rem_delegate_64,
    u64_div_rem_delegate;
    div_rem_trifecta_64,
    u64_div_rem_trifecta,
    i64_div_rem_trifecta;
    div_rem_asymmetric_64,
    u64_div_rem_asymmetric;
);
test!(
    u128,
    i128,
    div_rem_delegate_128,
    u128_div_rem_delegate,
    i128_div_rem_delegate;
    div_rem_trifecta_128,
    u128_div_rem_trifecta;
    div_rem_asymmetric_128,
    u128_div_rem_asymmetric;
);

#[test]
fn sanity_test() {
    assert_eq!(u128_div_asymmetric(1337 << 63, 42), 293610676506543696554);
}
