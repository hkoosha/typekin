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
