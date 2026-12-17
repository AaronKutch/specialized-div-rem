/// Generates a signed division function using an unsigned one. This uses wrapping arithmetic except
/// for division-by-zero.
#[macro_export]
macro_rules! impl_signed {
    (
        $(#[$attr:meta])*
        $signed_fn:ident, // name of the signed division function
        $unsigned_fn:ident, // name of the unsigned division function
        $zero_div_fn:ident, // function called with saturating quotient for division by zero
        $uX:ident, // unsigned integer type for the inputs and outputs of `$unsigned_fn`
        $iX:ident, // signed version of $uX
    ) => {
        /// Computes the quotient and remainder of `duo` divided by `div` and returns them as a
        /// tuple.
        $(#[$attr])*
        pub fn $signed_fn(duo: $iX, div: $iX) -> ($iX, $iX) {
            if div == 0 {
                let quo = if duo < 0 {
                    $iX::MIN
                } else if duo == 0 {
                    0
                } else {
                    $iX::MAX
                };
                return ($zero_div_fn(quo), duo);
            }

            // There is a way of doing this without any branches, but requires too many extra
            // operations to be faster.
            /*
            let duo_s = duo >> ($uX::BITS - 1);
            let div_s = div >> ($uX::BITS - 1);
            let duo = (duo ^ duo_s).wrapping_sub(duo_s);
            let div = (div ^ div_s).wrapping_sub(div_s);
            let quo_s = duo_s ^ div_s;
            let rem_s = duo_s;
            let tmp = $unsigned_fn(duo as $uX, div as $uX);
            (
                ((tmp.0 as $iX) ^ quo_s).wrapping_sub(quo_s),
                ((tmp.1 as $iX) ^ rem_s).wrapping_sub(rem_s),
            )
            */
            // this is problematic because LLVM likes to inline 4 times over
            /*
            match (duo < 0, div < 0) {
                (false, false) => {
                    let t = $unsigned_fn(duo as $uX, div as $uX);
                    (t.0 as $iX, t.1 as $iX)
                },
                (true, false) => {
                    let t = $unsigned_fn(duo.wrapping_neg() as $uX, div as $uX);
                    ((t.0 as $iX).wrapping_neg(), (t.1 as $iX).wrapping_neg())
                },
                (false, true) => {
                    let t = $unsigned_fn(duo as $uX, div.wrapping_neg() as $uX);
                    ((t.0 as $iX).wrapping_neg(), t.1 as $iX)
                },
                (true, true) => {
                    let t = $unsigned_fn(duo.wrapping_neg() as $uX, div.wrapping_neg() as $uX);
                    (t.0 as $iX, (t.1 as $iX).wrapping_neg())
                },
            }
            */
            // this retains the ability of LLVM to eliminate branches
            let duo_neg = duo < 0;
            let div_neg = div < 0;
            let mut duo = duo;
            let mut div = div;
            if duo_neg {
                duo = duo.wrapping_neg();
            }
            if div_neg {
                div = div.wrapping_neg();
            }
            let t = $unsigned_fn(duo as $uX, div as $uX);
            let mut quo = t.0 as $iX;
            let mut rem = t.1 as $iX;
            if duo_neg {
                rem = rem.wrapping_neg();
            }
            if duo_neg != div_neg {
                quo = quo.wrapping_neg();
            }
            (quo, rem)
        }
    };
}
