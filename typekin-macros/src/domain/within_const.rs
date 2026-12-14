// The subset check of `Within` proofs, over two forms (`domain::within`).
//
// Typekin compiles this file as a module, deciding primitive sources at
// expansion, and emits its text, every item private, into the generated
// scope of every target with a `Within` friend, where rustc's const
// evaluator runs it on the form the source publishes; `typekin-rt` holds
// it as `rt::within`, which `rt` targets import (`rt::engines`). A target
// emits the lines above the first heading and the parts under the headings
// that it calls (`rt::engines::Part`), the runtime all of them. One
// implementation serves all, which shapes the file: `//` comments only
// (those above items become the runtime's docs), `::core` paths, no `use`,
// no edition-specific syntax, `__typekin`-prefixed items (the generated
// scope is the caller's module when unhidden, `HideIn::Off`), `pub(crate)` for
// typekin's own use of the module (the emitted copy drops it), and stable
// `const fn` throughout. The generated scope may see the caller's items, so
// every parameter and local is `__`-prefixed and binds as `__name @ _` in a
// refutable pattern (a caller's `const __lo` is then an error, not a
// pattern; `zz_hide` drops both where no caller name reaches), and every
// primitive is written `::core::primitive::u128` (a caller's
// `type u128 = u8;` would replace it).
//
// Values are sign and magnitude, `(negative, magnitude)`, and zero is never
// negative, so one implementation covers every integer type up to `u128`
// and `i128`. A form is a modulus and its pieces, sorted by
// `(residue, lo)`; a piece `(residue, lo_negative, lo, hi_negative, hi)`
// holds the members `lo, lo + modulus, …, hi`, which all leave `residue`
// modulo the modulus.

pub(crate) type __TypekinWithinValue =
    (::core::primitive::bool, ::core::primitive::u128);

pub(crate) type __TypekinWithinPiece = (
    ::core::primitive::u128,
    ::core::primitive::bool,
    ::core::primitive::u128,
    ::core::primitive::bool,
    ::core::primitive::u128,
);

pub(crate) type __TypekinWithinForm<'a> =
    (::core::primitive::u128, &'a [__TypekinWithinPiece]);

// A counterexample of an enumeration proof: the left operand, the right
// one (none for a unary operation), and the result validation rejects.
pub(crate) type __TypekinWithinPair = (
    __TypekinWithinValue,
    ::core::option::Option<__TypekinWithinValue>,
    __TypekinWithinValue,
);

// -----------------------------------------------------------------------------
// Messages

// A message assembled during const evaluation, which `panic!` takes as one
// `&str`.
pub(crate) struct __TypekinWithinText {
    bytes: [::core::primitive::u8; 512],
    len: ::core::primitive::usize,
}

impl __TypekinWithinText {
    pub(crate) const fn new() -> Self {
        return Self {
            bytes: [0; 512],
            len: 0,
        };
    }

    // Appends `__text`, dropping the characters that do not fit.
    pub(crate) const fn push(
        &mut self,
        __text: &::core::primitive::str,
    ) {
        let __bytes = __text.as_bytes();
        let mut __index = 0;
        while __index < __bytes.len() {
            let __lead = __bytes[__index];
            let __width = if __lead < 0x80 {
                1
            }
            else if __lead >= 0xf0 {
                4
            }
            else if __lead >= 0xe0 {
                3
            }
            else {
                2
            };
            if self.len + __width > self.bytes.len() {
                return;
            }
            let mut __offset = 0;
            while __offset < __width {
                self.bytes[self.len] = __bytes[__index + __offset];
                self.len += 1;
                __offset += 1;
            }
            __index += __width;
        }
    }

    // Appends `__value` in decimal.
    pub(crate) const fn push_value(
        &mut self,
        __value: __TypekinWithinValue,
    ) {
        if __value.0 {
            self.push("-");
        }
        let mut __digits = [0u8; 39];
        let mut __count = 0;
        let mut __rest = __value.1;
        loop {
            __digits[__count] = b'0' + (__rest % 10) as ::core::primitive::u8;
            __count += 1;
            __rest /= 10;
            if __rest == 0 {
                break;
            }
        }
        while __count > 0 && self.len < self.bytes.len() {
            __count -= 1;
            self.bytes[self.len] = __digits[__count];
            self.len += 1;
        }
    }

    pub(crate) const fn as_str(&self) -> &::core::primitive::str {
        let (__text, _) = self.bytes.split_at(self.len);
        return match ::core::str::from_utf8(__text) {
            ::core::result::Result::Ok(__it @ _) => __it,
            ::core::result::Result::Err(_) => "",
        };
    }
}

// -----------------------------------------------------------------------------
// Outside the range

// The least member of `__form` outside `__min..=__max`. Piece ends are
// members: a piece starting below `__min` starts with one, and a piece
// ending above `__max` holds a first member past it.
const fn __typekin_within_outside(
    __form: __TypekinWithinForm,
    __min: __TypekinWithinValue,
    __max: __TypekinWithinValue,
) -> ::core::option::Option<__TypekinWithinValue> {
    let (__modulus, __pieces) = __form;
    let mut __least = ::core::option::Option::None;
    let mut __index = 0;
    while __index < __pieces.len() {
        let (_, __lo_negative, __lo, __hi_negative, __hi) = __pieces[__index];
        let (__lo, __hi) = ((__lo_negative, __lo), (__hi_negative, __hi));
        if __typekin_within_less(__lo, __min) {
            __least = __typekin_within_least(__least, __lo);
        }
        else if __typekin_within_less(__max, __hi) {
            let __past = match __typekin_within_after(__lo, __max, __modulus) {
                ::core::option::Option::Some(__it @ _) => __it,
                ::core::option::Option::None => __hi,
            };
            __least = __typekin_within_least(__least, __past);
        }
        __index += 1;
    }
    return __least;
}

// The least of `__start, __start + __step, …` above `__bound`; `None`
// beyond `u128::MAX`.
const fn __typekin_within_after(
    __start: __TypekinWithinValue,
    __bound: __TypekinWithinValue,
    __step: ::core::primitive::u128,
) -> ::core::option::Option<__TypekinWithinValue> {
    if __typekin_within_less(__bound, __start) {
        return ::core::option::Option::Some(__start);
    }
    return match __typekin_within_gap(__start, __bound) {
        ::core::option::Option::Some(__gap @ _) => {
            __typekin_within_jump(__start, __gap, __step)
        }
        ::core::option::Option::None => ::core::option::Option::None,
    };
}

// The least of `__start + __step, __start + 2 * __step, …` above
// `__start + __gap`; `None` beyond `u128::MAX`.
const fn __typekin_within_jump(
    __start: __TypekinWithinValue,
    __gap: ::core::primitive::u128,
    __step: ::core::primitive::u128,
) -> ::core::option::Option<__TypekinWithinValue> {
    let __jumps = match (__gap / __step).checked_add(1) {
        ::core::option::Option::Some(__it @ _) => __it,
        ::core::option::Option::None => return ::core::option::Option::None,
    };
    return match __jumps.checked_mul(__step) {
        ::core::option::Option::Some(__jump @ _) => {
            __typekin_within_add(__start, __jump)
        }
        ::core::option::Option::None => ::core::option::Option::None,
    };
}

// The lesser of `__least`, if any, and `__value`.
const fn __typekin_within_least(
    __least: ::core::option::Option<__TypekinWithinValue>,
    __value: __TypekinWithinValue,
) -> ::core::option::Option<__TypekinWithinValue> {
    return match __least {
        ::core::option::Option::Some(__it)
            if !__typekin_within_less(__value, __it) =>
        {
            ::core::option::Option::Some(__it)
        }
        _ => ::core::option::Option::Some(__value),
    };
}

// `__left < __right`.
const fn __typekin_within_less(
    __left: __TypekinWithinValue,
    __right: __TypekinWithinValue,
) -> ::core::primitive::bool {
    return match (__left.0, __right.0) {
        (true, false) => true,
        (false, true) => false,
        (false, false) => __left.1 < __right.1,
        (true, true) => __left.1 > __right.1,
    };
}

// `__value + __delta`; `None` above `u128::MAX`.
const fn __typekin_within_add(
    __value: __TypekinWithinValue,
    __delta: ::core::primitive::u128,
) -> ::core::option::Option<__TypekinWithinValue> {
    if !__value.0 {
        return match __value.1.checked_add(__delta) {
            ::core::option::Option::Some(__it @ _) => {
                ::core::option::Option::Some((false, __it))
            }
            ::core::option::Option::None => ::core::option::Option::None,
        };
    }
    if __delta >= __value.1 {
        return ::core::option::Option::Some((false, __delta - __value.1));
    }
    return ::core::option::Option::Some((true, __value.1 - __delta));
}

// `__hi - __lo` for `__lo <= __hi`; `None` otherwise or above `u128::MAX`.
const fn __typekin_within_gap(
    __lo: __TypekinWithinValue,
    __hi: __TypekinWithinValue,
) -> ::core::option::Option<::core::primitive::u128> {
    return match (__lo.0, __hi.0) {
        (false, false) => __hi.1.checked_sub(__lo.1),
        (true, true) => __lo.1.checked_sub(__hi.1),
        (true, false) => __lo.1.checked_add(__hi.1),
        (false, true) => ::core::option::Option::None,
    };
}

// -----------------------------------------------------------------------------
// Subset check

// The verdict of `__typekin_within_subset`.
pub(crate) enum __TypekinWithin {
    Proven,
    // A source member outside the target's raw range.
    Range(::core::primitive::bool, ::core::primitive::u128),
    // A source member inside the raw range but outside the target's form.
    Domain(::core::primitive::bool, ::core::primitive::u128),
    // The walk would take this many steps, above the budget.
    Budget(::core::primitive::u128),
}

// The steps the walk may take: far below `long_running_const_eval`.
pub(crate) const __TYPEKIN_WITHIN_BUDGET: ::core::primitive::u128 = 65_536;

// Whether every member of `__source` lies in `__min..=__max` and in
// `__target`; a counterexample is the least member that does not.
pub(crate) const fn __typekin_within_subset(
    __source: __TypekinWithinForm,
    __target: __TypekinWithinForm,
    __min: __TypekinWithinValue,
    __max: __TypekinWithinValue,
) -> __TypekinWithin {
    if let ::core::option::Option::Some(__it @ _) =
        __typekin_within_outside(__source, __min, __max)
    {
        return __TypekinWithin::Range(__it.0, __it.1);
    }

    // With `__step` the lcm of the moduli, each source piece splits into
    // `__step / __source_modulus` progressions of stride `__step`, and every
    // point of one progression leaves the same residue modulo the target's.
    let (__source_modulus, __source_pieces) = __source;
    let (__target_modulus, __target_pieces) = __target;
    let __divisor = __typekin_within_gcd(__source_modulus, __target_modulus);
    let __step =
        match (__source_modulus / __divisor).checked_mul(__target_modulus) {
            ::core::option::Option::Some(__it @ _) => __it,
            ::core::option::Option::None => {
                return __TypekinWithin::Budget(::core::primitive::u128::MAX);
            }
        };
    let __progressions = __step / __source_modulus;
    let __walks = match __progressions
        .checked_mul(__source_pieces.len() as ::core::primitive::u128)
    {
        ::core::option::Option::Some(__it @ _) => __it,
        ::core::option::Option::None => {
            return __TypekinWithin::Budget(::core::primitive::u128::MAX);
        }
    };
    let __steps = match __walks
        .checked_mul(__target_pieces.len() as ::core::primitive::u128 + 1)
    {
        ::core::option::Option::Some(__it @ _) => __it,
        ::core::option::Option::None => {
            return __TypekinWithin::Budget(::core::primitive::u128::MAX);
        }
    };
    if __steps > __TYPEKIN_WITHIN_BUDGET {
        return __TypekinWithin::Budget(__steps);
    }

    let mut __least = ::core::option::Option::None;
    let mut __index = 0;
    while __index < __source_pieces.len() {
        let (_, __lo_negative, __lo, __hi_negative, __hi) =
            __source_pieces[__index];
        let mut __offset = 0;
        while __offset < __progressions {
            if let ::core::option::Option::Some(__point @ _) =
                __typekin_within_walk(
                    (__lo_negative, __lo),
                    __offset * __source_modulus,
                    (__hi_negative, __hi),
                    __step,
                    __target,
                )
            {
                __least = __typekin_within_least(__least, __point);
            }
            __offset += 1;
        }
        __index += 1;
    }
    return match __least {
        ::core::option::Option::Some(__it @ _) => {
            __TypekinWithin::Domain(__it.0, __it.1)
        }
        ::core::option::Option::None => __TypekinWithin::Proven,
    };
}

// The first point of `__lo + __offset, __lo + __offset + __step, …` up to
// `__end` that no target piece covers. The points share one residue modulo
// the target's modulus, so the walk only visits that residue's pieces, in
// order.
const fn __typekin_within_walk(
    __lo: __TypekinWithinValue,
    __offset: ::core::primitive::u128,
    __end: __TypekinWithinValue,
    __step: ::core::primitive::u128,
    __target: __TypekinWithinForm,
) -> ::core::option::Option<__TypekinWithinValue> {
    let mut __point = match __typekin_within_add(__lo, __offset) {
        ::core::option::Option::Some(__it @ _) => __it,
        ::core::option::Option::None => return ::core::option::Option::None,
    };
    if __typekin_within_less(__end, __point) {
        return ::core::option::Option::None;
    }
    let (__target_modulus, __pieces) = __target;
    let __residue = __typekin_within_residue(__point, __target_modulus);
    let mut __index = 0;
    while __index < __pieces.len() && __pieces[__index].0 < __residue {
        __index += 1;
    }
    loop {
        while __index < __pieces.len()
            && __pieces[__index].0 == __residue
            && __typekin_within_less(
                (__pieces[__index].3, __pieces[__index].4),
                __point,
            )
        {
            __index += 1;
        }
        if __index == __pieces.len()
            || __pieces[__index].0 != __residue
            || __typekin_within_less(
                __point,
                (__pieces[__index].1, __pieces[__index].2),
            )
        {
            return ::core::option::Option::Some(__point);
        }

        // The piece covers every point up to its end; jump past it. A gap
        // too large to measure is reported as uncovered, and a jump beyond
        // `u128::MAX` lands beyond every value of any type, so beyond `__end`.
        let __gap = match __typekin_within_gap(
            __point,
            (__pieces[__index].3, __pieces[__index].4),
        ) {
            ::core::option::Option::Some(__it @ _) => __it,
            ::core::option::Option::None => {
                return ::core::option::Option::Some(__point);
            }
        };
        __point = match __typekin_within_jump(__point, __gap, __step) {
            ::core::option::Option::Some(__it @ _) => __it,
            ::core::option::Option::None => {
                return ::core::option::Option::None;
            }
        };
        if __typekin_within_less(__end, __point) {
            return ::core::option::Option::None;
        }
    }
}

// The Euclidean residue of `__value` modulo `__modulus`.
const fn __typekin_within_residue(
    __value: __TypekinWithinValue,
    __modulus: ::core::primitive::u128,
) -> ::core::primitive::u128 {
    let __rest = __value.1 % __modulus;
    if __value.0 && __rest != 0 {
        return __modulus - __rest;
    }
    return __rest;
}

pub(crate) const fn __typekin_within_gcd(
    __left: ::core::primitive::u128,
    __right: ::core::primitive::u128,
) -> ::core::primitive::u128 {
    let (mut __left, mut __right) = (__left, __right);
    while __right != 0 {
        let __rest = __left % __right;
        __left = __right;
        __right = __rest;
    }
    return __left;
}

// -----------------------------------------------------------------------------
// Closure by enumeration

// An operation an enumeration proof checks, named as typekin's closure
// proofs name it (`domain::closure::ClosureOp`).
pub(crate) enum __TypekinWithinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    DivEuclid,
    RemEuclid,
    BitAnd,
    BitOr,
    BitXor,
    // Amounts of at least the width yield nothing, or wrap under `Wrapping`.
    Shr,
    // Amounts of at least the width give 0 or -1.
    UnboundedShr,
    // Amounts of at least the width yield nothing, or wrap under `Wrapping`;
    // bits shifted past the width are lost.
    Shl,
    // Amounts of at least the width give 0.
    UnboundedShl,
    Neg,
    Not,
    Abs,
    // Signed rounds towards zero, unsigned down.
    Midpoint,
    Isqrt,
}

// What an operation yields where its exact result leaves the type.
pub(crate) enum __TypekinWithinPolicy {
    // Nothing, as checked arithmetic, which also yields nothing for
    // `MIN % -1` and `MIN.rem_euclid(-1)`.
    Checked,
    // The result modulo `2^8`.
    Wrapping,
    // The nearest bound of the type.
    Saturating,
}

// The right operands an enumeration proof takes.
pub(crate) enum __TypekinWithinOperand {
    // Every valid value: another value of the type.
    Valid,
    // Every value of the type: its primitive, or a friend.
    Every,
    // Every shift amount.
    Amount,
    // None: a unary operation.
    Unary,
}

// The first operand pair of an 8-bit type whose result `__valid` rejects,
// where `__valid[i]` says whether the raw value `i` (unsigned) or `i - 128`
// (signed) is valid, as `WITHIN_TABLE` publishes it. The left operand ranges
// over the valid values, the right one over `__operand`'s; a pair without a
// result (a zero divisor, overflow under `Checked`) is no counterexample.
// `None` proves every result of valid operands valid.
pub(crate) const fn __typekin_within_closed(
    __valid: &[::core::primitive::bool; 256],
    __signed: ::core::primitive::bool,
    __op: __TypekinWithinOp,
    __policy: __TypekinWithinPolicy,
    __operand: __TypekinWithinOperand,
) -> ::core::option::Option<__TypekinWithinPair> {
    let __offset: ::core::primitive::i32 = if __signed { 128 } else { 0 };
    // The right operands, once. An amount of 8 stands for every amount of
    // at least the width.
    let mut __rights = [0; 256];
    let mut __count = 0;
    let mut __right: ::core::primitive::i32 = 0;
    while __right < 256 {
        let __taken = match __operand {
            __TypekinWithinOperand::Valid => {
                __valid[__right as ::core::primitive::usize]
            }
            __TypekinWithinOperand::Every => true,
            __TypekinWithinOperand::Amount => __right <= 8,
            __TypekinWithinOperand::Unary => __right == 0,
        };
        if __taken {
            __rights[__count] = match __operand {
                __TypekinWithinOperand::Valid
                | __TypekinWithinOperand::Every => __right - __offset,
                _ => __right,
            };
            __count += 1;
        }
        __right += 1;
    }
    let (__rights, _) = __rights.split_at(__count);

    let mut __left: ::core::primitive::i32 = 0;
    while __left < 256 {
        if __valid[__left as ::core::primitive::usize] {
            let __lhs = __left - __offset;
            if let ::core::option::Option::Some((__rhs @ _, __result @ _)) =
                __typekin_within_row(
                    &__op,
                    &__policy,
                    __signed,
                    __lhs,
                    __rights,
                    __valid,
                )
            {
                let __rhs = match __operand {
                    __TypekinWithinOperand::Unary => {
                        ::core::option::Option::None
                    }
                    _ => ::core::option::Option::Some(__typekin_within_value(
                        __rhs,
                    )),
                };
                return ::core::option::Option::Some((
                    __typekin_within_value(__lhs),
                    __rhs,
                    __typekin_within_value(__result),
                ));
            }
        }
        __left += 1;
    }
    return ::core::option::Option::None;
}

// The first of `__rights` for which `__op` of the 8-bit value `__lhs` under
// `__policy` yields a result `__valid` rejects, and that result. A right
// operand is a shift amount, at least 0, for shifts, and ignored for unary
// operations. Each result is computed exactly in `i32`, then settled by the
// policy where it leaves the type.
pub(crate) const fn __typekin_within_row(
    __op: &__TypekinWithinOp,
    __policy: &__TypekinWithinPolicy,
    __signed: ::core::primitive::bool,
    __lhs: ::core::primitive::i32,
    __rights: &[::core::primitive::i32],
    __valid: &[::core::primitive::bool; 256],
) -> ::core::option::Option<(::core::primitive::i32, ::core::primitive::i32)> {
    let (__min, __max, __offset): (
        ::core::primitive::i32,
        ::core::primitive::i32,
        ::core::primitive::i32,
    ) = if __signed {
        (-128, 127, 128)
    }
    else {
        (0, 255, 0)
    };
    // Checked arithmetic also has no `MIN % -1` or `MIN.rem_euclid(-1)`.
    let __no_remainder = __signed
        && __lhs == __min
        && ::core::matches!(
            (__op, __policy),
            (
                __TypekinWithinOp::Rem | __TypekinWithinOp::RemEuclid,
                __TypekinWithinPolicy::Checked,
            )
        );
    let mut __index = 0;
    while __index < __rights.len() {
        let __rhs = __rights[__index];
        __index += 1;
        let __exact = match __op {
            __TypekinWithinOp::Add => __lhs + __rhs,
            __TypekinWithinOp::Sub => __lhs - __rhs,
            __TypekinWithinOp::Mul => __lhs * __rhs,
            __TypekinWithinOp::Div
            | __TypekinWithinOp::Rem
            | __TypekinWithinOp::DivEuclid
            | __TypekinWithinOp::RemEuclid
                if __rhs == 0 =>
            {
                continue;
            }
            __TypekinWithinOp::Rem | __TypekinWithinOp::RemEuclid
                if __no_remainder && __rhs == -1 =>
            {
                continue;
            }
            __TypekinWithinOp::Div => __lhs / __rhs,
            __TypekinWithinOp::Rem => __lhs % __rhs,
            __TypekinWithinOp::DivEuclid => __lhs.div_euclid(__rhs),
            __TypekinWithinOp::RemEuclid => __lhs.rem_euclid(__rhs),
            // Values of the type stay in it: sign extension commutes with
            // the bit operations.
            __TypekinWithinOp::BitAnd => __lhs & __rhs,
            __TypekinWithinOp::BitOr => __lhs | __rhs,
            __TypekinWithinOp::BitXor => __lhs ^ __rhs,
            // `!x` is `-x - 1` for a signed `x`, `255 - x` for an unsigned
            // one.
            __TypekinWithinOp::Not => {
                if __signed {
                    !__lhs
                }
                else {
                    255 - __lhs
                }
            }
            __TypekinWithinOp::Shr
            | __TypekinWithinOp::UnboundedShr
            | __TypekinWithinOp::Shl
            | __TypekinWithinOp::UnboundedShl => {
                match __typekin_within_shift(
                    __op,
                    __policy,
                    __signed,
                    __lhs,
                    __rhs,
                ) {
                    ::core::option::Option::Some(__it @ _) => __it,
                    ::core::option::Option::None => continue,
                }
            }
            __TypekinWithinOp::Neg => -__lhs,
            __TypekinWithinOp::Abs => {
                if __lhs < 0 {
                    -__lhs
                }
                else {
                    __lhs
                }
            }
            // `/` truncates towards zero, and the sum of two unsigned values
            // is never negative.
            __TypekinWithinOp::Midpoint => (__lhs + __rhs) / 2,
            __TypekinWithinOp::Isqrt => {
                if __lhs < 0 {
                    continue;
                }
                let mut __root = 0;
                while (__root + 1) * (__root + 1) <= __lhs {
                    __root += 1;
                }
                __root
            }
        };
        // Inside the type, every policy yields the exact result.
        let __result = if __exact < __min || __exact > __max {
            match __policy {
                __TypekinWithinPolicy::Checked => continue,
                __TypekinWithinPolicy::Wrapping => {
                    __typekin_within_wrap(__exact, __signed)
                }
                __TypekinWithinPolicy::Saturating => {
                    if __exact < __min {
                        __min
                    }
                    else {
                        __max
                    }
                }
            }
        }
        else {
            __exact
        };
        if !__valid[(__result + __offset) as ::core::primitive::usize] {
            return ::core::option::Option::Some((__rhs, __result));
        }
    }
    return ::core::option::Option::None;
}

// A shift of `__lhs` by `__amount`, which `Wrapping` takes modulo the width.
const fn __typekin_within_shift(
    __op: &__TypekinWithinOp,
    __policy: &__TypekinWithinPolicy,
    __signed: ::core::primitive::bool,
    __lhs: ::core::primitive::i32,
    __amount: ::core::primitive::i32,
) -> ::core::option::Option<::core::primitive::i32> {
    let (__left, __unbounded) = match __op {
        __TypekinWithinOp::Shl => (true, false),
        __TypekinWithinOp::UnboundedShl => (true, true),
        __TypekinWithinOp::UnboundedShr => (false, true),
        _ => (false, false),
    };
    let __amount = match (__unbounded, __policy) {
        (true, _) if __amount >= 8 => 8,
        (false, __TypekinWithinPolicy::Wrapping) => __amount % 8,
        (false, _) if __amount >= 8 => return ::core::option::Option::None,
        _ => __amount,
    };
    if !__left {
        // An arithmetic shift of the exact value is the floor of its
        // quotient; 8 places leave 0 or -1.
        return ::core::option::Option::Some(__lhs >> __amount);
    }
    if __amount == 8 {
        return ::core::option::Option::Some(0);
    }
    return ::core::option::Option::Some(__typekin_within_wrap(
        __lhs << __amount,
        __signed,
    ));
}

// `__value` modulo `2^8`, as the 8-bit type reads it.
const fn __typekin_within_wrap(
    __value: ::core::primitive::i32,
    __signed: ::core::primitive::bool,
) -> ::core::primitive::i32 {
    let __low = __value & 0xff;
    if __signed && __low > 127 {
        return __low - 256;
    }
    return __low;
}

// `__value` in sign and magnitude.
const fn __typekin_within_value(
    __value: ::core::primitive::i32
) -> __TypekinWithinValue {
    return (
        __value < 0,
        __value.unsigned_abs() as ::core::primitive::u128,
    );
}
