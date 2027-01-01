//! The macro for values that are written in the source code (ADR 0034).

/// Makes a typekin value from a constant and checks it while your code is
/// compiled. So nothing is left to check at runtime, and an invalid value is a
/// build error.
///
/// ```text
/// #[typekin::integral(domain = 1..)]
/// struct Port(u16);
///
/// let port = typekin::lit!(443 as Port);
/// let port = typekin::lit!(0 as Port); // error: Port: value not in 1..
/// ```
///
/// The value is a literal such as `443`, `-5` or `"abc"`, a name such as
/// `MAX`, or anything in parentheses: `lit!((MAX + 1) as Port)`. A path such as
/// `crate::MAX` needs the parentheses too.
///
/// There are two ways to use it:
///
/// - `lit!(443 as Port)` makes a `const` item. `cargo check` already reports an
///   invalid value.
/// - `lit!(const 443 as Packet<D>)` makes a `const { … }` block. Use it if the
///   type has generic parameters of the function around it, or `_`. Only
///   `cargo build` reports an invalid value.
///
/// It works for every type whose `try_make` is a `const fn`: integers, floats,
/// packed records, the value types of bitflags, and texts that are a
/// `&'static str`. So it does not work for a type with a domain and
/// `without = konst`, for a text that is a `String`, `Box<str>` or `Arc<str>`, or
/// for a bitflag value type that you wrote yourself.
#[macro_export]
macro_rules! lit {
    (const $value:literal as $ty:ty) => {
        const { <$ty>::__make_or_panic($value) }
    };
    (const $value:tt as $ty:ty) => {
        const { <$ty>::__make_or_panic($value) }
    };
    // Constants are not hygienic: with a short name, a constant of yours with
    // the same name in `$value` would be this one.
    ($value:literal as $ty:ty) => {{
        const __LIT_VALUE: $ty = <$ty>::__make_or_panic($value);
        __LIT_VALUE
    }};
    ($value:tt as $ty:ty) => {{
        const __LIT_VALUE: $ty = <$ty>::__make_or_panic($value);
        __LIT_VALUE
    }};
}
