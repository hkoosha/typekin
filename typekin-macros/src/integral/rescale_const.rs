// The arithmetic of `Rescale` friends (`integral::rescale`): the hull of a
// source's published form, and the linear map of a source value onto the
// target's hull.
//
// Typekin compiles this file as a module, deciding at expansion whether a
// form is one interval, and emits its text, every item private, into the
// generated scope of every target with a `Rescale` friend, where rustc's
// const evaluator reads the forms wrapper sources publish and the map runs
// on every call; `typekin-rt` holds it as `rt::rescale`, which `rt` targets
// import (`rt::engines`). A target emits the parts under the headings that
// it calls (`rt::engines::Part`): the map, and the hull for a wrapper
// source; the runtime all of them. One implementation serves all, which
// shapes the file: `//` comments only (those above items become the
// runtime's docs), `::core` paths, no `use`, no edition-specific syntax,
// `__typekin`-prefixed
// items (the generated scope is the caller's module when
// unhidden, `HideIn::Off`), `pub(crate)` for typekin's own use of the module (the
// emitted copy drops it), and stable `const fn` throughout. The generated
// scope may see the caller's items, so every parameter and local is
// `__`-prefixed and binds as `__name @ _` in a refutable pattern (a
// caller's `const __lo` is then an error, not a pattern; `zz_hide` drops
// both where no caller name reaches), and every primitive is written
// `::core::primitive::u128` (a caller's `type u128 = u8;` would replace it).
//
// Values are two's-complement bits in a `u128` (`value as u128` for every
// primitive integer), so one implementation covers every integer type up
// to `u128` and `i128`: the distance between two values of one type is
// their bits' `wrapping_sub`, exact below `2^128`. Nothing here can panic
// at run time: the map's arithmetic wraps or stays in range, and it divides
// only by its divisor, the source hull's span, a constant the proof shows
// nonzero, and by that divisor's high half once its top bit is set.
//
// `__TypekinRescalePiece` repeats `__TypekinWithinPiece`: each engine file
// stands alone.

// -----------------------------------------------------------------------------
// Hull

// What a published form gives a `Rescale` target to scale from.
pub(crate) enum __TypekinRescaleHull {
    // Every value from the least member to the greatest is a member: the
    // least member's bits and the span to the greatest.
    Interval(::core::primitive::u128, ::core::primitive::u128),
    // The source publishes no form, and its reason instead.
    Opaque,
    // A value between the least and the greatest member is missing.
    Holes,
    // Fewer than two members: there is no scale.
    Point,
}

// The two's-complement bits of a sign-magnitude value.
pub(crate) const fn __typekin_rescale_bits(
    __value: (::core::primitive::bool, ::core::primitive::u128)
) -> ::core::primitive::u128 {
    if __value.0 {
        return 0u128.wrapping_sub(__value.1);
    }
    return __value.1;
}

// `__left < __right` for sign-magnitude values; zero is never negative.
const fn __typekin_rescale_less(
    __left: (::core::primitive::bool, ::core::primitive::u128),
    __right: (::core::primitive::bool, ::core::primitive::u128),
) -> ::core::primitive::bool {
    return match (__left.0, __right.0) {
        (true, false) => true,
        (false, true) => false,
        (false, false) => __left.1 < __right.1,
        (true, true) => __left.1 > __right.1,
    };
}

// A piece of a published form: `(residue, lo_negative, lo, hi_negative,
// hi)`.
pub(crate) type __TypekinRescalePiece = (
    ::core::primitive::u128,
    ::core::primitive::bool,
    ::core::primitive::u128,
    ::core::primitive::bool,
    ::core::primitive::u128,
);

// The hull of a form (`(modulus, pieces)`, its pieces disjoint and ending
// in members) when its members are one interval: the pieces then hold
// exactly `span + 1` members.
pub(crate) const fn __typekin_rescale_hull(
    __form: ::core::option::Option<(
        ::core::primitive::u128,
        &[__TypekinRescalePiece],
    )>
) -> __TypekinRescaleHull {
    let (__modulus, __pieces) = match __form {
        ::core::option::Option::Some(__it @ _) => __it,
        ::core::option::Option::None => {
            return __TypekinRescaleHull::Opaque;
        }
    };
    if __pieces.is_empty() {
        return __TypekinRescaleHull::Point;
    }
    let mut __least = (__pieces[0].1, __pieces[0].2);
    let mut __greatest = (__pieces[0].3, __pieces[0].4);
    // The members counted so far, less one.
    let mut __steps = 0u128;
    let mut __index = 0;
    while __index < __pieces.len() {
        let __lo = (__pieces[__index].1, __pieces[__index].2);
        let __hi = (__pieces[__index].3, __pieces[__index].4);
        if __typekin_rescale_less(__lo, __least) {
            __least = __lo;
        }
        if __typekin_rescale_less(__greatest, __hi) {
            __greatest = __hi;
        }
        let __gap = __typekin_rescale_bits(__hi)
            .wrapping_sub(__typekin_rescale_bits(__lo));
        let __piece = match __index {
            0 => __gap / __modulus,
            _ => __gap / __modulus + 1,
        };
        __steps = match __steps.checked_add(__piece) {
            ::core::option::Option::Some(__it @ _) => __it,
            ::core::option::Option::None => return __TypekinRescaleHull::Holes,
        };
        __index += 1;
    }
    let __least = __typekin_rescale_bits(__least);
    let __span = __typekin_rescale_bits(__greatest).wrapping_sub(__least);
    if __span == 0 {
        return __TypekinRescaleHull::Point;
    }
    if __steps != __span {
        return __TypekinRescaleHull::Holes;
    }
    return __TypekinRescaleHull::Interval(__least, __span);
}

// -----------------------------------------------------------------------------
// Map

// How a rescaled value between two integers rounds.
pub(crate) enum __TypekinRescaleRound {
    // To the nearer integer, a tie away from zero.
    HalfAway,
    // Down, toward negative infinity.
    Floor,
    // Up, toward positive infinity.
    Ceil,
}

// `__left * __right` as 256 bits: `(high, low)`.
#[inline(always)]
const fn __typekin_rescale_wide(
    __left: ::core::primitive::u128,
    __right: ::core::primitive::u128,
) -> (::core::primitive::u128, ::core::primitive::u128) {
    let __half = ::core::primitive::u64::MAX as ::core::primitive::u128;
    let (__left_high, __left_low) = (__left >> 64, __left & __half);
    let (__right_high, __right_low) = (__right >> 64, __right & __half);
    let __low = __left_low.wrapping_mul(__right_low);
    let __cross = __left_low.wrapping_mul(__right_high);
    let __other = __left_high.wrapping_mul(__right_low);
    let __high = __left_high.wrapping_mul(__right_high);
    let __middle = (__low >> 64)
        .wrapping_add(__cross & __half)
        .wrapping_add(__other & __half);
    let __high = __high
        .wrapping_add(__cross >> 64)
        .wrapping_add(__other >> 64)
        .wrapping_add(__middle >> 64);
    return (__high, (__middle << 64) | (__low & __half));
}

// One digit of `__typekin_rescale_divide`: `(__top * 2^64 + __next) /
// __divisor` and its remainder, for `__top < __divisor`, `__next < 2^64`,
// and the divisor's top bit set. The estimate from the divisor's high half
// is at most two above the digit, and the test against its low half takes
// it down to the digit (Knuth's algorithm D, two-digit divisor).
#[inline(always)]
const fn __typekin_rescale_digit(
    __top: ::core::primitive::u128,
    __next: ::core::primitive::u128,
    __divisor: ::core::primitive::u128,
) -> (::core::primitive::u128, ::core::primitive::u128) {
    let __base = 1u128 << 64;
    let __divisor_high = __divisor >> 64;
    let __divisor_low = __divisor & (__base - 1);
    let mut __digit = __top / __divisor_high;
    let mut __rest = __top.wrapping_sub(__digit.wrapping_mul(__divisor_high));
    if __digit >= __base
        || __digit.wrapping_mul(__divisor_low) > ((__rest << 64) | __next)
    {
        __digit = __digit.wrapping_sub(1);
        __rest = __rest.wrapping_add(__divisor_high);
        if __rest < __base
            && (__digit >= __base
                || __digit.wrapping_mul(__divisor_low)
                    > ((__rest << 64) | __next))
        {
            __digit = __digit.wrapping_sub(1);
        }
    }
    // The remainder is below `__divisor`: its low 128 bits are exact.
    let __remainder =
        ((__top << 64) | __next).wrapping_sub(__digit.wrapping_mul(__divisor));
    return (__digit, __remainder);
}

// `(__high * 2^128 + __low) / __divisor` and its remainder, exact, for
// `__high < __divisor`: the quotient fits a `u128`. Long division in two
// 64-bit digits, the operands shifted so that the divisor's top bit is set.
#[inline(always)]
const fn __typekin_rescale_divide(
    __high: ::core::primitive::u128,
    __low: ::core::primitive::u128,
    __divisor: ::core::primitive::u128,
) -> (::core::primitive::u128, ::core::primitive::u128) {
    let __shift = __divisor.leading_zeros();
    let __divisor = __divisor << __shift;
    let __top = match __shift {
        0 => __high,
        _ => (__high << __shift) | (__low >> (128 - __shift)),
    };
    let __low = __low << __shift;
    let (__first, __top) =
        __typekin_rescale_digit(__top, __low >> 64, __divisor);
    let (__second, __rest) = __typekin_rescale_digit(
        __top,
        __low & (::core::primitive::u64::MAX as ::core::primitive::u128),
        __divisor,
    );
    return ((__first << 64) | __second, __rest >> __shift);
}

// `__left * __right / __divisor` and its remainder, exact, for
// `__left <= __divisor` and `__divisor > 0`: the quotient is at most
// `__right`. Both operands below `2^64` multiply in a `u128`; otherwise the
// 256-bit product is divided in 64-bit digits. It is always inlined, into
// the runtime's callers too, and they pass `__divisor` and `__right` as
// constants, so only one branch remains.
#[inline(always)]
pub(crate) const fn __typekin_rescale_muldiv(
    __left: ::core::primitive::u128,
    __right: ::core::primitive::u128,
    __divisor: ::core::primitive::u128,
) -> (::core::primitive::u128, ::core::primitive::u128) {
    if __divisor <= ::core::primitive::u64::MAX as ::core::primitive::u128
        && __right <= ::core::primitive::u64::MAX as ::core::primitive::u128
    {
        let __product = __left.wrapping_mul(__right);
        return (__product / __divisor, __product % __divisor);
    }
    // `__left <= __divisor` puts `__high` below `__divisor`.
    let (__high, __low) = __typekin_rescale_wide(__left, __right);
    return __typekin_rescale_divide(__high, __low, __divisor);
}

// `__value`, a member of the source hull `(least bits, span)`, mapped
// linearly onto the target hull, rounded as `__round` says: the target
// value's bits. `__signed`: the target type is signed, so a tie below zero
// rounds down, away from zero.
#[inline(always)]
pub(crate) const fn __typekin_rescale(
    __value: ::core::primitive::u128,
    __source: (::core::primitive::u128, ::core::primitive::u128),
    __target: (::core::primitive::u128, ::core::primitive::u128),
    __signed: ::core::primitive::bool,
    __round: __TypekinRescaleRound,
) -> ::core::primitive::u128 {
    let __offset = __value.wrapping_sub(__source.0);
    let (__quotient, __remainder) =
        __typekin_rescale_muldiv(__offset, __target.1, __source.1);
    let __rest = __source.1.wrapping_sub(__remainder);
    let __up = match __round {
        __TypekinRescaleRound::Floor => false,
        __TypekinRescaleRound::Ceil => __remainder != 0,
        __TypekinRescaleRound::HalfAway => {
            if __remainder != __rest {
                __remainder > __rest
            }
            else {
                // Halfway between the target value below and the one
                // above: up where the one below is not negative.
                let __below = __target.0.wrapping_add(__quotient);
                !__signed || (__below as ::core::primitive::i128) >= 0
            }
        }
    };
    let __steps = match __up {
        true => __quotient.wrapping_add(1),
        false => __quotient,
    };
    return __target.0.wrapping_add(__steps);
}
