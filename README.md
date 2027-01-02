# Typekin

Most numbers in a program follow a rule that only a comment knows:

```rust
struct Session {
    port: u16,  // 1..=1023 or 49152..=65535
    volume: u8, // 1..=100
    user: u64,  // an id: no arithmetic
    seq: u32,   // wraps: do not compare with `<`
}
```

Rust enforces one such rule itself. A `NonZeroU32` is checked once, cannot become zero afterwards, and lets
`Option<NonZeroU32>` fit in four bytes. Typekin is a procedural-macro crate that does the same for the rules you write:

```rust
#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

#[typekin::saturating(domain = 1..=100)]
pub struct Volume(u8);

#[typekin::nominal]
pub struct UserId(u64);

#[typekin::circular]
pub struct Seq(u32);

const HTTPS: Port = typekin::lit!(443 as Port); // `0 as Port` fails the build

fn main() {
    // One rule, checked at every way in: `try_make`, `FromStr`, operator results, Serde.
    assert_eq!(Port::try_make(0), Err(0));
    assert!("0".parse::<Port>().is_err());
    assert_eq!(HTTPS.raw(), 443);
    // Zero is not a port, so `None` is stored there.
    assert_eq!(size_of::<Option<Port>>(), size_of::<Port>());

    // Stops at 100, not at 255.
    let loud = Volume::try_make(90).unwrap();
    assert_eq!((loud + loud).raw(), 100);

    // On a number that wraps, `u32::MAX` comes right before 0.
    assert!(Seq::make(u32::MAX).precedes(Seq::make(0)));
}
```

These lines no longer compile:

| The line        | Why it is rejected                                                |
| --------------- | ----------------------------------------------------------------- |
| `Port(0)`       | the field is unreachable, even in the module that declares `Port` |
| `user_id + 1`   | an id has no arithmetic                                           |
| `seq_a < seq_b` | a number that wraps has no `<`; `precedes` handles the wrap       |

A `domain` says which values a type holds. An overlay, such as `saturating`, `nominal`, or `circular`, says which
operations it has. A friend says which other types it works with.

## A wrong claim fails the build

Two of the declarations below make a claim that `cargo check` proves: every `Percent` is a valid `Byte`, and every
`Version` fits in six bits.

```rust
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=255, friend = Within for Percent)]
pub struct Byte(u16);

#[typekin::integral(domain = ..64)]
pub struct Version(u8);

#[typekin::packed(repr = u8)]
pub struct Tag {
    #[bits(0..6)]
    pub version: Version,
    #[bit(7)]
    pub sealed: bool,
}

fn main() {
    let half = Percent::try_make(50).unwrap();
    let version = Version::try_make(3).unwrap();
    // All three are proven valid. A release build does not validate the first, and with the
    // `unsafe` overlay on `Percent` and `Version`, not the other two either.
    assert_eq!((half / half).raw(), 1);
    assert_eq!(Byte::of(half).raw(), 50);
    assert_eq!(Tag::make(TagValues { version, sealed: true }).raw(), 0b1000_0011);
}
```

A claim that is false is a compile error that names a value that breaks it:

```text
// `domain = 1..=255` on `Byte`:
error[E0080]: evaluation panicked: Percent not within Byte: value not in 1..=255: 0

// `domain = ..=64` on `Version`:
error[E0080]: evaluation panicked: Version does not fit bits 0..6 of Tag: value needs more than 6 bits: 64
```

An operation that cannot leave the domain, such as `Percent / Percent`, skips its check. What typekin cannot prove keeps
it. Optimized assembly comparisons for covered integral and float operations verify that typekin code matches primitive
equivalents after inlining. On x86-64, adding two `u32` values restricted to multiples of four takes two instructions
with the proof, the same as raw addition, and ten with the check ([ADR 0005](adr/adr0005__closure_proofs.md)).

## Find your comment

| The comment | The declaration | What you get |
| --- | --- | --- |
| `// never 0` | `integral(domain = 1..)` | `NonZero` storage: `Option<T>` is no larger than `T` |
| `// 0..=100` | `integral(domain = ..=100)` | one check at every way in; operations proven to stay inside skip it |
| `// clamped to 1..=100` | `saturating(domain = 1..=100)` | `+`, `-`, `*`, and `/` stop at the bounds |
| `// an id` | `nominal` | `==` and hashing; no arithmetic, no ordering |
| `// wraps` | `circular` | wrapping `+` and `-`, and `precedes`; no `<` |
| `// must not overflow` | `sequential` | `+` and `-` panic on overflow in every build |
| `// a position, not a length` | `point` with `produce`, and `delta` | `a - b` is a `delta`; `a + b` does not compile |
| `// a cap on sizes` | `limit` | `limit < len` compiles; `limit * 2` does not |
| `// a revision: only goes up` | `counter` | `FIRST` and `next()`; no operators |
| `// bit 0 = read, bit 1 = write` | `bitflag` on an enum | named flags, set operations, and text as in the `bitflags` crate |
| `// the low 6 bits` | `packed` with `#[bits(0..6)]` | a typed field; a type that may not fit is a compile error |
| `// never NaN` | `normalized_float` | `Eq`, `Ord`, and `Hash`: a float that can be a map key |
| `// 3 to 30 letters or digits` | `text(len = 3..=30, chars = [ascii_alphanumeric])` | one pass, no allocation of its own; edits are checked again |
| `/// Valid: 200..=60000` | `domain = 200..=60000, overlay = error` | the rustdoc paragraph and the error text come from the rule |

`integral` and `domain` are described under [What a type holds](#what-a-type-holds-domain), and the overlays, from
`saturating` to `counter`, under [Integral production and overlays](#integral-production-and-overlays). The other kinds
of types are [floats](#floats-typekinnormalized_float), [text](#text-typekintext), [bitflags](#bitflag-typekinbitflag),
and [packed records](#packed-records-typekinpacked).

## Types that meet

A newtype is isolated on purpose, but real code crosses between types. By hand, a crossing is `.raw()` out and a
constructor back in: the check runs again, or someone skips it. A friend is a crossing that the target type approves
once:

```rust
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=1000, friend = Make + Rel for Percent)]
pub struct Score(u16);

fn main() {
    let percent = Percent::try_make(70).unwrap();
    // Cannot fail: every `Percent` is a valid `Score`.
    let score = Score::of(percent);
    // `Rel` grants comparison. `score + percent` does not compile: `Math` was not granted.
    assert!(score >= percent);
}
```

See [Who a type knows](#who-a-type-knows-friends) for the capabilities, for friends that need a conversion function, and
for the proofs between types.

## What it costs

- An operator on a type with a `domain` panics, in every build, when its result leaves the domain. Overflow follows
  `overflow-checks`, as in plain Rust. The `checked_*` forms return `Option`, and the `checked` overlay turns every
  failure into a `Result`.
- The check runs after every operator: `a + b - c` panics on an invalid `a + b`, even where the final value would be
  valid. `map` checks once, at the end.
- A check that is not proven runs on every construction and every operation.
- Generated code has no `unsafe` by default. So a friend's value is checked at run time even where its type proves it
  valid, and a type such as `0..=100` gets no niche for `Option`. The `unsafe` overlay removes both costs for the type
  that has it. A value of that type that your own `unsafe` code builds outside its domain is then undefined behavior.
- The macros run on every rebuild of the crate that uses them. 100 integer declarations expand to about 4.8 MB and take
  about 1.3 s of warm `cargo check` ([ADR 0041](adr/adr0041__expansion_modes.md)).
- Operators in constants need nightly and the Cargo feature `nightly`. Construction and `raw` are `const` on stable, so
  `lit!` works there.
- It needs Rust 1.101 or newer, and it makes no backward-compatibility guarantees before version 1.0.0.

[The Catch](#the-catch), [Generated `unsafe` code](#generated-unsafe-code), and [Const mode](#const-mode) have the
details.

## Getting started

Add `typekin` to your `Cargo.toml`. You don't need to depend on the other [workspace crates](#workspace-crates)
directly.

Integers, floats, bitflags, and packed records work with the default features. A `String` text needs the `facet_alloc`
feature, float `math = std` needs `facet_std`, and `overlay = serde` needs `facet_serde` (see
[Facet traits](#facet-traits)).

Generated integral, float, bitflag, and packed code requires neither `std` nor `alloc` (except float `math = std`) and
does not allocate. Allocation in caller-provided callbacks, conversions, or Serde backends is outside Typekin's
generated code.

Working examples are available in the repository's [examples](typekin-example/examples) directory. Each `my_*.rs` there
has its macro expansion checked in beside it as `my_*_exp.rs`, so you can read what a declaration generates.

The rest of this document is the reference. It follows three questions about a type:
[what it holds](#what-a-type-holds-domain), [what it does](#what-a-type-does-operators-and-overlays), and
[who it knows](#who-a-type-knows-friends). The other kinds of types come next, then the settings shared by all of them.

## What a type holds: `domain`

A handwritten `Port::new` checks its rule in one place. The rule then has to be repeated wherever else a value can come
from: `FromStr`, a derived `Deserialize`, the result of every operator, and the declaring module itself, where `Port(0)`
compiles. A `domain` states the rule once. Every generated way into the type runs it, and [hiding](#hiding) closes the
others.

### Validation

Place each constraint at the macro root. `domain` takes a set of values, functions of your own, or both. A function is
called on the value, `_`, by a path with a `::`: `self::check(_)`, `Self::check(_)`, `::other::check(_)`. It returns
`bool` and only narrows the whole domain, by `&`: `domain = (1..=9 | 20..) & self::a(_) & self::b(_)`. The set is
checked first, then each function in order.

```rust
const fn is_valid_port(it: u16) -> bool { it != 0 }

#[typekin::integral(domain = self::is_valid_port(_))]
struct Port(u16);

fn main() {
    assert_eq!(Port::try_make(8080).map(Port::raw), Ok(8080));

    // A rejected checked construction returns the raw value.
    assert_eq!(Port::try_make(0), Err(0));
}
```

Integral types also implement `FromStr`. Parsing first uses the wrapped primitive's parser and then applies the same
validation; either failure returns `Err(())`, or the zero-sized `{Type}ParseError` with `overlay = error`. Use
`without = from_str` to omit this implementation.

An unvalidated integral has raw `make`. Configuring `domain` suppresses that constructor and exposes
`try_make(raw) -> Result<Self, Raw>` instead. The rustdoc of every validated integral or float type ends with a
generated line such as ``domain = `1..`, storage = `NonZeroU64` ``: the valid values, your functions, and what the field
stores.

`domain` is the set of accepted raw values, written as a set expression. Its parts are ranges (`2..=4`, `87..`, `..10`),
listed values (`{5}`, `{1, 3, 7}`), multiples (`mul(3)`), predicates (`is_power_of_two`, `is_positive`, `is_negative`),
and the values for which a pure integer function lies in a set (`abs in ..=1000`, `count_ones in {1}`,
`rem_euclid(16) in {3}`, `ilog2 in 3..=5`) or outside it (`abs !in ..=1000`). Zero has no `ilog2`: it is in no
`ilog2 in S` and in every `ilog2 !in S`. Combine them with `!` (complement), `&` (intersection), `|` (union), and
parentheses. One precedence rule applies: `&` binds tighter than `|`, as in Rust, so `..5 | 10.. & ..20` is
`..5 | (10.. & ..20)`. Wherever else two readings are possible, the domain is rejected and asks for parentheses: an `in`
set is never followed by `|` or `&` (`abs in (..5 | 10..)` or `(abs in ..5) | 10..`, not `abs in ..5 | 10..`). `!` takes
the set right after it, so `!1..5` needs no parentheses. A function's set is excluded with `!in`; a leading `!`, as in
`!abs in ..3`, is rejected, and so is a `!` right after `in`, as in `abs in !..3`. Inside parentheses it is allowed:
`abs in (..10 & !{3})`.

```rust
// In 1..12 or 87.., but not 10, and not a multiple of 3:
#[typekin::integral(domain = (1..12 | 87..) & !{10} & !mul(3))]
struct Code(u32);

fn main() {
    assert!(Code::try_make(7).is_ok());
    assert!(Code::try_make(9).is_err());
    // Zero is outside the domain, so `Code` uses `NonZeroU32` storage:
    assert_eq!(size_of::<Option<Code>>(), size_of::<Code>());
}
```

Constants are integer literals (an optional suffix must match the operand type) or the operand type's `MIN`/`MAX`,
optionally negated; arithmetic, parenthesized constants, other paths, and calls are rejected, so `1..10 - 2` is an
error, not `1..8`. A single value is a set only in braces: `{5}`. A function's result type types its constants: `abs` on
`i32` yields `u32`. Divisors must be at least 2. A constant outside a fixed-width operand type is an error at the
constant (`-5..10` on `u8`); only `usize` and `isize` fold a constant that fits at some pointer widths and not at
others, so `..=70_000` on `usize` admits every value at 16 bits. Typekin merges and sorts overlapping or adjacent ranges
and drops redundant exclusions (`!{c}`), never adding a comparison, and rejects a domain that admits every value or none
at every pointer width, decided on the exact set (`{1} | !{1}`, `mul(2) & !mul(2)`). The set is checked before your
functions; all must accept the value. Generated construction and enabled mathematical or bitwise operations reject
values that fail them.

Every integer-backed type, bitflag value type, and packed record publishes its domain as `<T as IntKin>::DOMAIN`
(`FloatKin` for floats); with `use typekin::prelude::*;` it reads as `T::DOMAIN`. `DOMAIN.min()` and `DOMAIN.max()`
return the least and greatest valid value as `Self`; a type without a `domain` has the raw type's extremes. Both are
`Option`, absent where typekin cannot compute them: beside functions, for a domain it cannot bound
(`count_ones in {3}`), and for a float domain under `mul` or holding only NaN. `const { T::DOMAIN.min().unwrap() }`
turns that absence into a compile error. `DOMAIN.domain_dsl()` is the domain as written, functions included: `_` if
every value is accepted, and a packed record's fields. Where the domain is one interval, `make_clamped(raw)` returns the
nearest valid value and `from_f64_clamped(f64)` rounds half away from zero first, returning `None` only for NaN:

```rust
use typekin::prelude::*;

#[typekin::integral(domain = -50..=50)]
pub struct Offset(i16);

fn main() {
    const LOW: Offset = const { Offset::DOMAIN.min().unwrap() };
    assert_eq!((LOW.raw(), Offset::DOMAIN.max().map(Offset::raw)), (-50, Some(50)));
    assert_eq!(Offset::DOMAIN.domain_dsl(), Some("-50..=50"));
    assert_eq!(Offset::make_clamped(80).raw(), 50);
    assert_eq!(Offset::from_f64_clamped(-2.5).map(Offset::raw), Some(-3));
    assert_eq!(Offset::from_f64_clamped(f64::INFINITY).map(Offset::raw), Some(50));
    assert!(Offset::from_f64_clamped(f64::NAN).is_none());
}
```

A domain with holes or functions, no domain, the `nominal` and circular overlays, and bitflag value types get neither
clamping constructor. Floats have only `make_clamped`, which panics on NaN.

### Error types

`overlay = error` replaces the raw value and `()` in the fallible results with generated types: the enum `{Type}Error`
(`Invalid(Raw)`, `Unrepresentable` with a friend whose value may not fit the raw type, and `Arithmetic` under `checked`)
for `try_make`, `try_map`, `try_of`, and `checked` operators, and the zero-sized `{Type}ParseError` for `FromStr`. Each
has `message()`, `Display`, and `core::error::Error`, and no `Result` grows. The names are fixed: the error of `Level`
is `LevelError`. On a `bitflag`, the overlay belongs on the macro itself and is for the value type, so the error of
`PermValue` is `PermValueError`.

`error_msg = "retries must be 1 to 10"` words the rejection of a value for your users. It works with and without
`overlay = error`, since panics, `lit!`, and Serde report a rejection too.

Where several checks can fail, the error names the one that did. A numeric error finds it when asked, by running the
checks again: `Display` and `rejected_by()`, which returns the function's name. Text has a variant per function, named
after it: `UsernameError::IsShort` for `self::is_short(_)`.

```rust
#[typekin::integral(domain = 200..=60000, overlay = error)]
pub struct IntervalMs(u32);

fn main() {
    let rejected = IntervalMs::try_make(70000).unwrap_err();
    assert_eq!(rejected, IntervalMsError::Invalid(70000));
    assert_eq!(rejected.to_string(), "IntervalMs: value not in 200..=60000: 70000");
}
```

### Compile-time literals

`typekin::lit!` makes a value from a constant and checks it at compile time. An invalid constant fails the build,
including under `cargo check`, and a valid one leaves no check and no panic path in the program.

```rust
use typekin::lit;

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

#[typekin::integral(domain = 1..)]
pub struct Tagged<T>(u32);

const HTTPS: Port = lit!(443 as Port);
const BASE: u16 = 8000;

fn first<T>() -> Tagged<T> {
    return lit!(const 1 as Tagged<T>);
}

fn main() {
    let ssh = lit!(22 as Port);
    let proxy = lit!((BASE - 7080) as Port);
    assert_eq!((HTTPS.raw(), ssh.raw(), proxy.raw()), (443, 22, 920));
    assert_eq!(first::<u8>().raw(), 1);
}
```

`lit!(0 as Port)` reports:

```text
error[E0080]: evaluation panicked: Port: value not in 1..=1023 | 49_152..=65_535
```

- The value is a literal (also `-5`), a name such as `MAX`, or anything in parentheses. A path such as `crate::MAX`
  needs the parentheses too.
- `lit!(VALUE as Type)` checks in a `const` item, which cannot use the generic parameters of the function around it.
  `lit!(const VALUE as Type)` checks in a `const` block, which can, and which also infers arguments: `Tagged<_>`.
  `cargo check` does not report an invalid value in this form; `cargo build` does.
- It works for every type with a `const` `try_make`: integers, floats, packed records, the value types of bitflags
  (`PermValue`), and `&'static str` texts. So it does not work for a type with a `domain` and `without = konst`, for a
  `String`, `Box<str>`, or `Arc<str>` text, or for a bitflag value type that you wrote yourself.

### Hiding

`integral` (and its overlay entry points), the float macros, `text`, `bitflag`, and `packed` place the annotated type
and everything generated for it in a private module and re-export the type (and a bitflag's value type or a packed
record's values struct) where the macro was written. The tuple constructor and a private value field are then
unreachable even from the defining module, so the only ways in are the generated, validating constructors. Because of
the re-export, additional inherent implementations and derives remain available.

```rust
#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);
// expands roughly to:
//   mod __port { pub struct Port(u16); /* impls */ }
//   pub use __port::Port;

fn main() {
    let port = Port::try_make(443).unwrap();
    assert_eq!(port.raw(), 443);
    // `Port(5)` and `port.0` do not compile, even in this module.
}
```

- The module is `__` plus the snake-cased type name (`PageHeader` → `__page_header`). Hiding cannot be turned off: code
  that reached the field could store a value outside the domain, which the generated code trusts. Two types whose
  snake-cased names match (`HTTPServer` and `HttpServer`) cannot share a module.
- No name of the defining module reaches the generated code by import: there is no `use super::*`, except for rustdoc
  links. Generated locals, generic parameters and traits therefore have plain names (`value`, `T`, `Make`), and
  primitives are written `::core::primitive::u8`. The defining module's own names (a type `Make`, a `const value`, a
  `type u8 = u16`) never collide with them. Beside a parameter of your own, as in `struct W<T>`, the generated one is
  `__T`.
- Names of yours that move into the module must not start with a lowercase letter, as generated locals do: the type's,
  its `const` parameters', the nodes' of an embedded `tree`, and those you choose (`value_name`). A
  chosen name must also not start with `__` or repeat another name generated beside the type.
- Callbacks, friend types, and private helpers of the defining module resolve as usual: the expansion writes `is_port`
  as `super::is_port`, and adjusts `self::` and `super::` paths in the configuration and item for the extra level. Names
  in the prelude stay as they are, so write `self::Result` for your own `Result`. A bare path into a dependency does not
  resolve: write `::uuid::Uuid`, or import it.
- A declaration inside a function body cannot see items declared in that function from the module; move them to module
  level.
- Place additional `derive` attributes below the Typekin attribute. A derive written above it cannot reach the private
  field.

## What a type does: operators and overlays

Without a `domain` or an overlay, a typekin type behaves like its primitive: `a + b` returns the type, and a primitive
operand works too.

```rust
#[typekin::integral]
struct Quantity(usize);

fn main() {
    let this: Quantity = Quantity::make(321);
    let that: Quantity = Quantity::make(123);
    let it: Quantity = this + that + 222usize;
    // 321 + 123 + 222 = 666
    assert_eq!(it.into_u64(), 666u64);
}
```

Two things change that. A `domain` makes every operator check its result, which is [the catch](#the-catch). An overlay
says what kind of number the type is and leaves out the operators that kind does not have. A `u64` id that is
multiplied, and two wrapping sequence numbers compared with `<`, both compile on primitives and both are bugs; under
`nominal` and `circular` neither compiles (see
[Integral production and overlays](#integral-production-and-overlays)).

### The Catch

Mathematical and bitwise operations can produce results rejected by a configured validator. Instead of returning a
`Result`, these operations panic on invalid output. They can be disabled, leaving callers to extract raw values, operate
on them, and reconstruct the value through checked construction.

These validation panics affect types that reject part of their underlying domain; ordinary integer failures such as
division by zero can also panic. Validation occurs after every generated operator call, not only after a whole
expression. Rust evaluates `foo + 1 + 2` as `(foo + 1) + 2`, and each `+` must produce a validated value. Consequently,
an intermediate result rejected by the validator panics even if a later operation would produce an accepted final value.
To validate only a final result, extract the raw value, do the primitive operations (using checked arithmetic when
overflow must be handled), and reconstruct with `try_make`.

Validation has a runtime cost on every checked construction and generated operation. When the invariant is a
development-time diagnostic rather than a release guarantee, the validator can compile to a no-op outside debug builds,
just as Rust disables overflow checks in release:

```rust
#[inline(always)]
const fn is_div_by_3(raw: usize) -> bool {
    // In debug builds, every checked value must be divisible by 3:
    #[cfg(debug_assertions)] return raw % 3 == 0;

    // Inlines to a no-op and vanishes in release:
    #[cfg(not(debug_assertions))] return true;
}

#[typekin::integral(domain = self::is_div_by_3(_))]
struct Foo(usize);

fn main() {
    let lhs = Foo::try_make(6).unwrap();
    let rhs = Foo::try_make(3).unwrap();

    // Panics in debug builds: 6 / 3 = 2, which fails `is_div_by_3`:
    let _: Foo = lhs / rhs;
}
```

Integer-backed types generate `try_map`, which returns the rejected final raw value, and `map`, which panics when final
validation fails. The closure runs once and intermediate primitive values are not validated. Primitive overflow and
closure panics retain their normal Rust behavior. The `nominal` overlay leaves out both methods.

Operations that cannot leave the domain skip the check. For every integer, typekin decides at expansion, per operation
and right-hand-side type and at every pointer width, whether every result is valid. A proof needs written evidence for
the operation and evaluates at most 64 operand part pairs per width (8 parts of a same-type operand), merging the
nearest parts of larger domains; `overlay = max_proof_budget` raises that to 256 (16 parts) and `without = proven` turns
proofs off. Intervals, holes, lenses and multiples (`mul`) qualify. Your functions are opaque to it; see below for what
happens then. Proven operations compile without validation and document "Cannot fail validation"; a proof also drops the
overflow or division-by-zero test the domain rules out. The operators of a `saturating` type never validate, as they
stop at the bounds of the domain. The rest keep their check. Under `checked` nothing is proven.

```rust
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);
```

`Percent / Percent` is proven and `Percent + Percent` is not: `1 + 100` is outside `..=100`. `Port | Port` is proven,
but `Port | u16` is not, so it keeps its check. The runnable [proofs example](typekin-example/examples/my_proven.rs)
uses both types.

Typekin cannot look into the functions of a domain, but the compiler can run them. Where there are at most 256 values to
try, it tries every one of them for each operation that your program uses, and the operation skips its check if every
result is valid. That covers `u8` and `i8`, and wider types whose domain admits at most 256 values without the
functions. If some result is not valid, the operation keeps its check; the build never fails because of that.

```rust
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(domain = self::is_even(_))]
pub struct Even(u8);
```

`Even + Even`, `Even & u8` and `Even << u32` compile to the bare operation. `Even / Even` and `Even + u8` can give an odd
number, so they validate. A right-hand side of a primitive or a friend type is tried on `u8` and `i8` only.

The catch: your function runs while your program is compiled, on every value that the rest of the domain admits. If it
panics for one of them, the build fails; `without = proven` avoids that for wider types. Each operation that you use
costs some milliseconds of `cargo build`. Operations you don't use cost nothing, and neither does `cargo check`.

### Who checks: the `checked` overlay

Validation always runs, in every build. Arithmetic overflow and shifts past the bit width follow Cargo's
`overflow-checks`, as in plain Rust: they panic in debug builds and wrap in release builds unless the release build sets
`overflow-checks = true`; `/ 0` and `MIN / -1` panic in every build. The `checked` overlay makes failures surface as
`Result` instead of a panic. It selects no arithmetic, so it combines with any other overlay in either order
(`overlay = [sequential, checked]`); fixed-overlay macros such as `sequential` don't take it, so write such a type with
`integral` or a float macro. A function never changes its signature, so under `checked` a form that would have to panic
is omitted, and the type's generated API cannot panic:

| Overlay           | Validation | `sequential` overflow | `/ 0`, `MIN / -1` | Overflow, shift ≥ BITS    |
| ----------------- | ---------- | --------------------- | ----------------- | ------------------------- |
| without `checked` | panics     | panics                | panics            | as `overflow-checks` says |
| with `checked`    | `Err`      | `Err`                 | `Err`             | `Err`                     |

For a fallible operation on a default type, use its `checked_*` form (`a.checked_add(b)`), which returns `None` on any
failure.

```rust
use typekin::prelude::*;

#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

fn main() {
    let ninety = Percent::try_make(90).unwrap();
    // The fallible form of every operation, typed as in `core`:
    assert_eq!(ninety.checked_add(ninety), None);
    assert_eq!(ninety.checked_add(5u8).map(Percent::raw), Some(95));
    // The regular form panics on validation in every build, and on overflow as `overflow-checks` says:
    assert_eq!((ninety + 5u8).raw(), 95);
}
```

Every operation that can fail has a `checked_op` form returning `Option<T>`, where `T` is the operation's output
(`Self`, or the `produce` target), and `None` for overflow, division by zero, and an invalid result alike.
`overlay = checked_all` adds checked forms for the operations that cannot fail. Besides it there is one regular form:
the trait impl (`a + b`, `-a`, `a += b`; no inherent `add()`) or, without a trait, the named method (`pow()`).

### Integral production and overlays

`#[typekin::integral]` can use `produce` to configure one result type for all non-assignment operators:

```rust
#[typekin::delta(without = konst)]
struct Offset(i64);

#[typekin::integral(
    without = konst,
    produce = Point::into_offset(_) -> Offset,
)]
struct Point(u32);

impl Point {
    fn into_offset(difference: u32) -> Offset {
        return Offset::make(difference.into());
    }
}

fn main() {
    let difference: Offset = Point::make(7) - Point::make(3);
    assert_eq!(difference.raw(), 4);
}
```

The callback receives the operation's raw result exactly once. Its target need not be `Copy`, an integer-backed type, or
a friend. Constructors, raw access, comparisons, conversions, `map`, `try_map`, and explicitly named integer methods
keep their normal result types. Assignment operators are unavailable because they must leave `Self` in place.

The raw result is computed with the type's arithmetic (wrapping, checked, or primitive), but it is never validated as
the source type: neither its `domain`, functions included, nor `NonZero` storage reject it. A point's difference is not
a position, so `Row(i32)` with `domain = 0..144` produces the offset `-40` from `10 - 50`. Validation is the target's
job, typically in the callback's `make` or `try_make`. Under `checked` the output is `Result<Type, _>` and fails only
where the operation has no result (overflow, division by zero). Rust checks the callback's visibility, signature, and
constness. In a const operator, the callback must itself be const-callable.

When the raw result is the output, name the type's primitive instead of a callback:

```rust
#[typekin::point(domain = f64::MIN..=f64::MAX, produce = f64)]
struct Reading(f64);

fn main() {
    let high = Reading::try_make(f64::MAX).unwrap();
    let low = Reading::try_make(f64::MIN).unwrap();
    let difference: f64 = high - low;
    assert_eq!(difference, f64::INFINITY);
}
```

`produce = f64` behaves like `produce = identity(_) -> f64`: the same arithmetic, `Result<f64, _>` under `checked`, and
no assignment operators. It must name the type's own primitive; use a callback to convert to another. No overlay
defaults to it: an unsigned point such as `Row(u32)` would underflow on `10 - 50`.

Overlays select the ordinary arithmetic policy and default API surface:

| Overlay      | Arithmetic                                      | Ordering                                   |
| ------------ | ----------------------------------------------- | ------------------------------------------ |
| `int`        | Primitive Rust arithmetic                       | Default `Ord` / `PartialOrd` behavior      |
| `sequential` | Checked; panics on overflow or underflow        | Ordinary linear ordering                   |
| `wrapping`   | Primitive `wrapping_*` arithmetic               | Ordinary linear ordering                   |
| `circular`   | Primitive `wrapping_*` arithmetic               | No `Ord` / `PartialOrd`; serial `precedes` |
| `delta`      | Primitive `wrapping_*` arithmetic               | No `Ord` / `PartialOrd`; no `precedes`     |
| `point`      | Unchanged; primitive arithmetic when used alone | Unchanged                                  |
| `nominal`    | None; no operators                              | No ordering; `Eq` and `Hash`               |
| `counter`    | `next()`, checked; no operators                 | Ordinary linear ordering                   |
| `limit`      | None; no operators                              | Linear; compares with its primitive        |
| `saturating` | Saturates at the domain's bounds                | Ordinary linear ordering                   |

Each overlay except `int` also has a fixed-overlay attribute macro: `#[typekin::sequential(...)]`,
`#[typekin::wrapping(...)]`, `#[typekin::circular(...)]`, `#[typekin::delta(...)]`, `#[typekin::point(...)]`,
`#[typekin::nominal(...)]`, `#[typekin::counter(...)]`, `#[typekin::limit(...)]`, and `#[typekin::saturating(...)]`.
Each is equivalent to `#[typekin::integral(overlay = NAME, ...)]` and takes the arguments of `integral`. Its own
`overlay` takes `unsafe` and every [feature](#what-a-type-has-overlay-and-without) beside its own overlay, which comes
first unless you write it elsewhere in the list: `#[typekin::sequential(overlay = [unsafe, display])]`. Use `integral`
to combine several roles.

```rust
use typekin::prelude::*;

#[typekin::nominal]
pub struct UserId(u64);

#[typekin::counter(domain = 1..)]
pub struct Revision(u64);

#[typekin::limit(domain = 1..=65535, overlay = primitive_left)]
pub struct PayloadLimit(usize);

#[typekin::saturating(domain = 1..=100)]
pub struct Volume(u8);

fn main() {
    assert_eq!(UserId::make(7), UserId::make(7));
    assert_eq!(Revision::FIRST.next().raw(), 2);
    assert!(2048usize > PayloadLimit::try_make(1024).unwrap());
    let loud = Volume::try_make(90).unwrap();
    assert_eq!(loud + loud, const { Volume::DOMAIN.max().unwrap() });
}
```

- `nominal` values are only told apart: they keep construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`, and `Clone`, and
  drop every operator, ordering, conversion, number format, `AsRef`, the `core_*` groups, `FromStr`, and `map`.
- `counter` adds `FIRST` (the lowest valid value), `next()`, which panics past the domain, `saturating_next()`, and
  `checked_next()`, and drops every operator. `FIRST` is found at expansion, so functions in the domain are an error.
- `limit` keeps comparison with its primitive (`limit < len`; `len > limit` with `overlay = primitive_left`) and the
  lossless `into_*`. It drops every operator, so no `limit * 2` can leave the domain at run time, and the fallible
  conversions (`overlay = conversions` brings them back).
- `saturating` clamps `+`, `-`, `*`, `/`, their assignments, and signed `Neg` at the bounds of the domain, not the
  primitive's; only division by zero can fail. The domain must be one interval without functions, and `%` and the
  bitwise operators are errors.

For `circular`, `delta`, and `sequential`, same-type `+`, `-`, and their assignments remain enabled. Primitive
arithmetic, bitwise operators, shifts, the `core_*` groups, and a bit of access are disabled by default. `wrapping`
retains the normal integral API surface. A later overlay can bring operators back; they then follow the wrapping or
checked policy of the last role that has one. Bitwise operations retain ordinary bitwise semantics.

`point` models positions rather than offsets. It uses the same restricted API as `circular`, `delta`, and `sequential`,
additionally disables `+` and `+=`, and leaves subtraction enabled. Compose it with an arithmetic overlay, such as
`[circular, point]` or `[sequential, point]`. It preserves that overlay's arithmetic, storage, ordering, and `precedes`.
Configure `produce` for point differences; the offset type and conversions are not inferred.

`produce` and the overlay's arithmetic apply to every right-hand side: the type, its own primitive, and every `Math` or
`Bit` friend. A right-hand type with an output or arithmetic of its own, such as point-plus-offset beside a generated
point-minus-point, or `Current * Voltage = Power`, is an ordinary `impl Add<Offset> for Point` you write. Typekin
generates one concrete impl per right-hand type, so yours compiles beside them, also on generic types. Build the result
with `make` or `try_make` so it is validated like a generated one.

`delta` is `circular` without the method `precedes`. Use it for signed or unsigned relative changes, where serial
precedence is meaningless. It keeps circular's primitive storage and wrapping arithmetic.

`wrapping` keeps the storage any overlay gets and ordinary `Ord` and `PartialOrd`. `circular` removes linear ordering
and emits `precedes`. `delta` keeps the same arithmetic but omits serial precedence. All three overlays wrap at the
primitive width, but they intentionally model different APIs.

Physical storage rewriting requires a private tuple field.

`overlay` accepts one overlay or an ordered list, stacked like the layers of a layered filesystem. The base is typekin's
defaults; each overlay in list order applies its configuration. For each setting an overlay either has a say (turns it
on, turns it off, or sets a value) or has none, and the layer below shows through. A later overlay can bring back what
an earlier one removed where it has a say. An overlay is only a name and takes no settings. Besides the overlays below,
the list takes [features](#what-a-type-has-overlay-and-without) such as `display`, each of which turns on one group of
traits or methods. Conflicts are checked on the resolved result: a counter API with circular arithmetic is an error at
the overlay that set the latter of the two. An overlay listed twice is an error. Each overlay's say (on, off, or a
value; — is no say):

| Overlay | Arithmetic, ordering | `+` `-` `Neg` | `*` `/` `%`, bitwise, shifts, `core_*`, bit access | Other |
| -------------- | --------------------------------------- | ----------------------- | ---------------------------------------------------- | --------------------------------------------- |
| `int` | primitive, linear, ordered | on | on; `core_overflow` — | primitive caps Math, Bit, Rel |
| `wrapping` | `wrapping_*`, linear, ordered | on | on; `core_overflow` — | primitive caps Math, Bit, Rel |
| `sequential` | checked, linear, ordered | on | off | no primitive caps |
| `saturating` | saturating, linear, ordered | on | `*` `/` on; the rest off | no primitive caps |
| `circular` | `wrapping_*`, circular, `precedes` | on | off | no ordering; no primitive caps |
| `delta` | `wrapping_*`, circular, no `precedes` | on | off | no ordering; no primitive caps |
| `point` | — | `+`, `Neg` off; `-` — | off | no primitive caps |
| `counter` | checked, linear, ordered | off | off | counter API on; no primitive caps |
| `limit` | — | off | off | fallible conversions off; primitive cap Rel |
| `nominal` | no ordering | off | off | conversions, formatting, `map`, counter off |
| `checked` | — | — | — | failures are reported; nothing else |
| `step` | — | — | — | `Step` on; nothing else |
| `unsafe` | — | — | — | generated code may use `unsafe`; nothing else |

So `[circular, point]` wraps, is circular, and keeps only `-`; `[point, circular]` is plain `circular`;
`[counter, sequential]` is `sequential` with the counter API; `[nominal, int]` has int's operators and ordering but
keeps nominal's removed conversions and formatting, which int has no say on. `[nominal, number_format]` is a nominal
type with number formats; in `[number_format, nominal]` the role turns them off again.

`tree` uses its annotated trait as a seal rather than a marker node. It emits branch traits and zero-sized leaves that
implement every ancestor branch. Each branch extends its semantic parent and the seal.

```rust
#[typekin::tree(
    Direction{
        In,
        Out,
        },
)]
trait MakerSeal {}

/// `point - point` is generated and gives an offset; `point + offset` keeps
/// the point, so it is written by hand.
#[typekin::integral(
    without = konst,
    overlay = [circular, point],
    produce = Self::into_offset(_) -> SeqOffset<D>,
)]
struct SeqPoint<D: Direction>(u32);

#[typekin::delta(without = konst)]
struct SeqOffset<D: Direction>(i32);

impl<D: Direction> SeqPoint<D> {
    fn into_offset(difference: u32) -> SeqOffset<D> {
        return SeqOffset::make(difference as i32);
    }
}

impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
    type Output = Self;

    fn add(
        self,
        offset: SeqOffset<D>,
    ) -> Self {
        return Self::make(self.raw().wrapping_add(offset.raw() as u32));
    }
}

fn main() {
    let maximum = SeqPoint::<Out>::make(u32::MAX);
    let next = maximum + SeqOffset::<Out>::make(1);
    let difference: SeqOffset<Out> = next - maximum;
    assert_eq!(next.raw(), 0);
    assert_eq!(difference.raw(), 1);
}
```

`precedes` compares the backing bit patterns around the wrapping circle. Equality and values exactly half the numeric
space apart do not precede each other. Use `raw()` for deliberate linear bit-pattern ordering. Matching `In` operations
work independently; mixing `SeqPoint<Out>` with `SeqOffset<In>` or `SeqPoint<In>` does not compile. `Self`-qualified
callbacks refer to the left-hand type.

Omitted node visibility inherits its parent; a top-level node inherits the seal's visibility. Add a visibility only
where it differs, such as `pub(crate) In`.

The runnable [TCP sequence example](typekin-example/examples/my_tcp.rs) models directional sequence points and offsets,
including typed `SND.NXT`, `RCV.NXT`, and `SND.UNA` state. Run `cargo +stable run -p typekin-example --example my_tcp`.
It demonstrates sequence arithmetic and stream separation, not a TCP transport.

Only `circular` has the method `precedes`. `circular` and `delta` have no linear order, so `ordering` after them is an
error. A generated bitflag value type takes the storage overlays `plain_storage`, `enum_storage`, and `niche_storage`,
and features, in the nested `integral` configuration, which has no `produce`; `unsafe` belongs on the bitflag itself.
Bitflag domains must include zero.

The `step` overlay implements the nightly `core::iter::Step`, so ordinary ranges of the type iterate values. It needs
typekin's `nightly` feature and, in your crate, `#![feature(step_trait)]`. Unless `without = konst`, the implementation
is `const`, which needs more [feature gates](#const-mode). Like `checked`, it stands beside any other overlay
(`overlay = [sequential, step]`). A domain must be one interval: a step past it is `None` from `forward_checked`, a
panic from `forward` (a saturating type stops at the end), and the end with the overflow flag from
`forward_overflowing`. `Step` cannot represent holes or report overflow, so `step` with a domain with holes, a function,
a circular overlay, or a `checked` step that can fail is an error.

```rust
#![feature(step_trait)]

#[typekin::integral(without = konst, overlay = step)]
struct Ordinal(u8);

fn main() {
    let values: Vec<_> = (Ordinal::make(2)..=Ordinal::make(4))
        .map(Ordinal::raw)
        .collect();
    assert_eq!(values, [2, 3, 4]);
}
```

### Conversions and ASCII

`into_*` and `From` on the primitive (`u8::from(digit)`, `digit.into()`) exist for every primitive that holds all values
the type can hold; the other targets get a checked `try_into_*` and `TryFrom` (`u8::try_from(wide)`, `wide.try_into()`,
`Error = ()`). With a private value field the domain decides, not just the raw type:

```rust
#[typekin::integral(domain = 0..=9)]
struct Digit(u128);

fn main() {
    let digit = Digit::try_make(7).unwrap();
    let small: u8 = digit.into();
    assert_eq!(small, 7);
    assert_eq!(u16::from(digit), 7);
    assert_eq!(digit.into_i8(), 7);
}
```

A public value field can hold any raw value, so it keeps the raw type's conversions. So does a domain typekin cannot
bound, such as one using `count_ones`; functions only reject more and do not widen the bounds.

An integer-backed type forwards the primitive's methods in groups: `core_bits` (`count_ones`, `rotate_left`, `ilog2`, …,
and `BITS`), `core_bytes` (`to_be_bytes`, `from_le`, …), and `core_math` (`abs`, `pow`, `div_euclid`, `midpoint`, …) are
on by default; `overlay = core_overflow` adds the `wrapping_*`, `saturating_*`, `overflowing_*`, and `strict_*` methods.
Unsigned integer-backed types also read their raw value in parts (`byte0`, `word1`, …; `without = bit_access` removes
them). Only unsigned types have `funnel_shl` and `funnel_shr`.

`overlay = core_ascii` forwards `u8`'s ASCII methods: the `is_ascii*` queries, `eq_ignore_ascii_case`, `escape_ascii`,
and `to_ascii_uppercase` and `to_ascii_lowercase`, which return `Self` and validate it. It is off by default and an
error on any type other than `u8`.

## Who a type knows: friends

`From<A> for B` tells the whole program that an `A` becomes a `B`, in one way, for every use. A friend is declared on
the target type and says what one other type may do with it: construct it (`Make`), compare with it (`Rel`), or take
part in its arithmetic (`Math`) or its bitwise operations (`Bit`). The same source type can be a friend of two targets
through two different conversions.

Friendship is an infallible contract, not an expected-failure conversion mechanism. If conversion failure is expected,
Rust's `TryFrom` or `TryInto` is likely better suited.

### Friendship is consuming

Friend capabilities gate construction and operations. Integral automatically includes itself and its backing integer for
operations, and grants raw/widening construction when unvalidated; bitflag registers its enum/value pair. Further types
are declared explicitly, under `friend` or `mapped`. Conversions consume their inputs. Text compares with itself and
with a string slice on its right (`name == "abc"`), with no friend, so a text `Rel` friend is an error; integral
comparisons against another type require a `Rel` friend.

### `friend` and `mapped`

Two keys declare which other types may take part, and what they may do. Both read like an `impl` line:

| Key | Accepts | Checks |
| --------------------------------------------- | ----------------------------------------------- | ------------------------------ |
| `friend = Make for Percent` | primitives and types that publish their values | skipped only where proven |
| `mapped = Make for self::minutes(Duration)` | any type, through your own function | always run |

```rust
use std::time::Duration;

#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

const fn minutes(it: Duration) -> u64 { it.as_secs() / 60 }

#[typekin::integral(
    domain = ..=1000,
    friend = [Make + Rel for Percent, u16],
    mapped = Make for self::minutes(Duration) -> u64,
)]
pub struct Score(u16);

fn main() {
    // Every `Percent` is a valid `Score`, so nothing is checked.
    assert_eq!(Score::of(Percent::try_make(7).unwrap()).raw(), 7);
    // The result of `minutes` is always checked.
    assert_eq!(Score::of(Duration::from_secs(120)).raw(), 2);
    assert_eq!(Score::try_of(Duration::from_secs(60 * 1001)).unwrap_err(), Some(1001));
    // As a `u16`, 65536 would be a valid 0.
    assert_eq!(Score::try_of(Duration::from_secs(60 * 65_536)).unwrap_err(), None);
}
```

The syntax is `[CAPABILITY + ... for] TYPE`, one entry or a bracketed list, with `FUNCTION(TYPE)` in place of the type
under `mapped`. Without a capability, integers and floats grant `Math`; text needs `Make` and a bitflag's root needs
`Bit`. `of` panics on an invalid value and `try_of` returns `try_make`'s error. For an integer friend whose value may
not fit the raw type, the error is an `Option`: `Some` holds the rejected raw value, and `None` means that the value
does not fit. With `overlay = error` it is `Unrepresentable` instead.

The function returns the raw type, and rustc rejects any other. To return another integer, as `minutes` does, declare it
after `->`: `FUNCTION(TYPE) -> INTEGER`. Its value is tested before the cast, so prefer this to a cast in your function,
which can turn an invalid value into a valid one before typekin sees it. Only `Make` takes an integer that may not fit,
so name it: the default is `Math`. Only integer types accept a return type, a bitflag's root not included.

A `friend` must publish its values. That is a primitive, whose domain is its whole type, or a type that implements
`IntKin`, `FloatKin`, or `TextKin`, as every typekin type does. Its value is its own `raw()`, or for text
`into_inner()`. Anything else is a compile error that points to `mapped`. `Within` and `Rescale` need a proof, so only
`friend` takes them.

A check is skipped only for a friend that also vouches for its values (see
[Proofs between types](#proofs-between-types)). One that does not is checked like a `mapped` type. Which of the two it
is, is known at compile time.

- `Make` skips validation where a vouched friend's domain proves the target's, and otherwise validates all of it. Your
  own functions and `parsed` always run. A value that the raw type cannot hold is rejected before the cast.
- `Rel`, `Math`, and `Bit` have no way to reject a value, so rustc proves that every value of the friend fits the raw
  type, and a declared return type must always fit it. A float target needs that for `Make` too, since a rounded value
  would be another number.

Text takes other text types the same way, whatever owns the text:

```rust
#[typekin::text(domain = {"draft", "published"})]
pub struct Stage(String);

// Every `Stage` is a valid `Status`. With `overlay = unsafe`, `Stage` would vouch for that, and nothing would be
// checked again.
#[typekin::text(
    domain = {"draft", "published", "archived"},
    friend = Make for Stage,
)]
pub struct Status(String);

fn main() {
    let stage = Stage::try_from_str("draft").unwrap();
    assert_eq!(Status::of(stage).raw(), "draft");
}
```

A type with a public field publishes every value of its raw type, since any value can be written into it, so such a
friend is validated.

#### Example: operators with `mapped` types

With friendships, one can have full control over *how* different types are cast to each other and how they interact. For
example, if `PageId(u8)`, `PageState(u8)` and `PageData(u8)` are to be combined into a single `PageHeader(u32)` before
being written to disk:

```rust
// `mapped` takes any type: [CAPABILITY + ... for] FUNCTION(TYPE).
// With no capability, the default (`Math`) is assumed.
#[typekin::integral(mapped = [
    Math + Rel for id_to_header(PageId),
    state_to_header(PageState),
    PageData::to_header(PageData),
])]
struct PageHeader(u32);
// VALUE:   0b00000000_00000000_00000000_00000000;
// FORMAT:  ^ID......^ ^STATE.^ ^UNUSED^ ^DATA..^

#[derive(Copy, Clone)]
struct PageId(u8);
#[inline(always)]
fn id_to_header(it: PageId) -> u32 { (it.0 as u32) << 24 }

#[derive(Copy, Clone)]
struct PageState(u8);
#[inline(always)]
fn state_to_header(it: PageState) -> u32 { (it.0 as u32) << 16 }

#[derive(Copy, Clone)]
struct PageData(u8);
impl PageData {
    #[inline(always)]
    fn to_header(self) -> u32 { self.0 as u32 }
}

fn main() {
    let id = PageId(0b0000_0101);
    let state = PageState(0b1010_1010);
    let data = PageData(0b1111_1111);

    // Each conversion places its source in a separate byte of the header:
    let mut header = PageHeader::make(0);
    header |= id;
    header |= state;
    header |= data;
    let expected = 0b00000101_10101010_00000000_11111111;
    assert_eq!(header.raw(), expected);
    // FORMAT:     ^ID......^ ^STATE.^ ^UNUSED^ ^DATA..^

    assert!(header > PageId(0));
}
```

For a fixed bit layout, a [packed record](#packed-records-typekinpacked) proves at compile time that every field fits
its bits.

### Standalone protocols: `#[typekin::friend]`

`#[typekin::friend]` declares a conversion protocol. The conversion consumes its source, and `Target::of` passes the
resulting relation to `Target::of_parts`. The `mapped` argument accepts one declaration or a bracketed list:

```rust
#[typekin::friend(
    // The two types talk to each other over `u8`-typed values.
    relation = u8,
    // `Source` can participate in `Make` operations with `Target`. That is, its value can be used to construct new `Target`
    // instances. The conversion happens through `Source::into_relation`.
    mapped = Make for Source::into_relation(Source),
)]
struct Target(u8);

impl Target {
    fn of_parts(relation: u8) -> Self { Self(relation) }
}

struct Source(u8);
impl Source {
    fn into_relation(self) -> u8 { self.0 }
}

fn main() {
    // The generated `of` method accepts instances of `Source` and knows how to
    // extract the relation value and construct a Target using the defined
    // `of_parts`
    let source = Source(7);
    let target = Target::of(source);
    assert_eq!(target.0, 7);
}
```

Standalone `#[typekin::friend]` generates `Self::of` for the relation and every `mapped` type; targets provide
`fn of_parts(relation) -> Self`, and `scope` controls where the generated protocol is placed. A relation has no domain
to prove anything against, so there is no `friend` key, and the configured `of_parts` function always runs, including
its own checks. Relations and inputs can both be non-`Copy`. A type declared twice must name the same function both
times. `value = T` converts the relation with `Into<T>`, and `method = IDENT` names the generated conversion method.
Under `scope = self` the protocol's traits are named after the item (`VolumeSeal`, `VolumeMake`), so two protocols fit
in one module.

### Capabilities

```rust
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]

struct Foo(u32);
impl Foo { const fn to_u32(self) -> u32 { self.0 } }
const fn is_valid(value: u32) -> bool { value != 0 }

#[typekin::integral(
  friend = Bit for u16,       // Only bitwise operations
  mapped = Foo::to_u32(Foo),  // Omitted capabilities default to Math
  domain = self::is_valid(_), // Reject invalid raw values in checked construction
)]
struct Example(u32);
```

Capabilities are explicit: `Make` gates `of`, `Bit` gates bitwise operations and implies `Make`, and `Math` enables
construction, arithmetic, and bitwise operations. `Rel` enables `==`, `!=`, `<`, `<=`, `>`, and `>=` against `Copy`
friends; the friend's `Copy` is checked where it is declared. `Within` grants `Make` once proven (see "Proven
friendship"), and `Rescale` adds `rescale` (see "Rescaling friends"). A type declared twice, under either key, is an
error.

A primitive friend with `Rel`, `Math`, or `Bit` must fit at every pointer width (`friend = Rel for u16` on a `u8`-backed
type is an error), and a wider `Make` friend is range-tested before the cast, so `0x1_0000_0007u64` is rejected rather
than stored as 7.

The type's own primitive is a `Rel` friend under `int`, `wrapping`, and `limit` (and for floats), so `percent == 5u8`
compiles. The mirrored `5u8 == percent` needs `overlay = primitive_left`: an impl on a primitive is seen by every crate
that links the type's, and beside `u8`'s own `PartialEq<u8>` it makes `byte == "5".parse().unwrap()` ambiguous there.

### Proven friendship (`Within`)

`Within for Source` implies `Make`, and rustc proves at compile time that every value of the source lies in the target's
domain. A failed proof is a compile error naming the least counterexample. For a primitive, and for a type that vouches
for its values (see [Proofs between types](#proofs-between-types)), `of` skips validation and compiles to a plain cast:

```rust
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::integral(
    domain = ..=255,
    friend = [Within for Percent, Within for u8],
)]
pub struct Byte(u16);

// `Within for Byte` on `domain = 1..` fails with:
// Byte not within Positive: value not in 1..: 0
```

Sources are integer-backed types, bitflag value types, packed records, or primitive integers. A float target takes only
exact sources: float sources of its own primitive kind, whose bits move unchanged, `f32` into `f64`, which is always
exact (±0, infinities, and NaN included), and integer sources whose every value the target represents exactly (magnitude
up to 2^24 for `f32` and 2^53 for `f64`, or larger values the source's domain proves are multiples of a sufficient power
of two; `u16`/`i16` into `f32`, `u32`/`i32` into `f64`). The refutation names the first inexact value. A proof never
rounds, so `f64` into `f32` and a float source into an integer target are errors at the capability. Typekin types
publish their domain as `<T as IntKin>::DOMAIN` (`FloatKin` for floats), and the proof reads the value through `raw()`,
which every typekin type has. Functions are opaque to the proof except for 8-bit sources, whose validation table rustc
checks against the target's own validation. A generic target whose proof does not depend on its parameters (the source
type and the target's functions name none of them) proves during `cargo check`, as a non-generic one does. Otherwise, it
proves where it is instantiated, so `cargo build`, not `cargo check`, reports its failures; `Rescale` follows the same
rule.

### Rescaling friends (`Rescale`)

`Rescale for Source` maps the source's range linearly onto the target's: `Percent::rescale(channel)` instead of
`(v * 100 + 127) / 255` and an `expect`.

```rust
#[typekin::integral(domain = ..=255)]
pub struct Channel(u16);

#[typekin::integral(
    domain = ..=100,
    friend = [Rescale for Channel, Rescale for u64],
)]
pub struct Percent(u8);

fn main() {
    let channel = Channel::try_make(128).unwrap();
    assert_eq!(Percent::rescale(channel).raw(), 50);
    assert_eq!(Percent::rescale(u64::MAX).raw(), 100);
}
```

A primitive source spans its whole type, a typekin source its published domain, and the target its domain (or its raw
type without one). The value rounds half away from zero (`round = floor | ceil` changes that for every `Rescale` friend
of the type), is computed exactly in 128 bits (256 where a span exceeds 64), and is built without validating the result.
The source's value is checked first if its type does not vouch for it. The catches: both sides must be one interval at
every pointer width, so a source with holes or a single value is a compile error, and a target with functions in its
domain or holes, and floats on either side, reject it. `Rescale` grants no `Make`: `of` would cast, not scale.

### Proofs between types

Friends and packed fields read another type's published domain, `<T as IntKin>::DOMAIN` (`FloatKin` for floats,
`TextKin` for text), and remove checks on that evidence only where the domain is vouched for (`DOMAIN.is_vouched()`).
Vouching is the domain's `unsafe` `vouched()` builder call, whose contract is that every value safe code can obtain as
the type lies in the domain. Every typekin type publishes its domain, but vouches for it only with the
[`unsafe` overlay](#generated-unsafe-code). The source needs the overlay, not the target. Without it, the default, the
type can still be a `friend`, with every compile-time proof, but its values are checked at run time too: `Make` and
`Within` validate them, `Rel`, `Math`, and `Bit` test that they fit the raw type, and `Rescale` that they lie in the
published range. Except for `Make`, a value that fails is one its type published wrongly, and it panics, under `checked`
as well. A handwritten type can be a `friend` too: it needs a `raw()` (or `into_inner()`) method and an `IntKin`,
`FloatKin`, or `TextKin` impl; `vouched()` is its author's choice. The traits and domain types live in `typekin::proof`
(the `typekin-proof` crate, re-exported by `typekin::prelude`), which is part of `typekin` whatever its features, so
types in both [modes](#facet-traits) prove each other. The proofs run only at compile time. The few functions of the
crate that generated code calls at run time are small, such as the one behind `Rescale`.

```rust
use typekin::prelude::*;

#[typekin::integral(domain = 1..=50, overlay = unsafe)]
pub struct Level(u8);

// Proven at compile time. Without its `unsafe` overlay, `Level` would not vouch and would also be checked at run time.
#[typekin::integral(domain = 1..=100, friend = Within for Level)]
pub struct Score(u8);

fn main() {
    println!("vouched: {}", <Level as IntKin>::DOMAIN.is_vouched());
    assert_eq!(Score::of(Level::try_make(50).unwrap()).raw(), 50);
}
```

## Floats: `#[typekin::normalized_float]`

`f64` has no `Eq`, `Ord`, or `Hash`, because NaN is not equal to itself. So a float cannot be a map key, and sorting
needs `total_cmp` or an `unwrap`. The float macros give `f32` and `f64` newtypes the same configuration as integers,
NaN-aware validation, and `Eq`, `Ord`, and `Hash` when validation rules NaN out.

There are three float macros. They differ only in how they treat NaN and `-0.0`:

| Macro              | NaN                | `-0.0`             | `Eq`, `Ord`, `Hash`                           |
| ------------------ | ------------------ | ------------------ | --------------------------------------------- |
| `normalized_float` | rejected           | stored as `0.0`    | yes                                           |
| `ieee_float`       | allowed by default | kept               | only if the domain excludes NaN and a zero    |
| `total_float`      | allowed by default | sorts before `0.0` | yes, by `total_cmp` and the bits of the value |

**ATTENTION:** Usually, using floats for anything that needs to be exact, or can be, is a bad idea, even if it may have
fractional parts (time, currency, money, age, …). Count the smallest unit in an integer type instead, such as cents or
milliseconds.

If you do not want to deal with `-0.0`, then prefer `normalized_float`. Its values can be compared, sorted, and used as
keys. Per write, that costs one addition and at most one check for NaN. It needs a private value field for that, since a
public one could store NaN.

```rust
use std::collections::BTreeSet;

#[typekin::normalized_float(domain = 0.0..=1.0)]
pub struct Unit(f64);

fn main() {
    assert!(Unit::try_make(f64::NAN).is_err());
    assert!(Unit::try_make(-0.0).unwrap().raw().is_sign_positive());

    let half = Unit::try_make(0.5).unwrap();
    let set = [half, half].into_iter().collect::<BTreeSet<_>>();
    assert_eq!(set.len(), 1);
}
```

`ieee_float` treats both exactly as `f64` does. Choose it if NaN means something to you, such as a missing measurement,
or if the sign of zero matters: `1.0 / 0.0` is infinity, and `1.0 / -0.0` is negative infinity.

```rust
use typekin::prelude::*;

#[typekin::ieee_float(without = konst)]
pub struct Meters(f64);

fn main() {
    let width = Meters::make(2.5);
    assert_eq!((-width * 2.0).raw(), -5.0);

    // Checked conversions reject rounding, NaN, and out-of-range values.
    assert_eq!(Meters::make(4.0).try_into_u8(), Ok(4));
    assert_eq!(Meters::make(4.5).try_into_u8(), Err(()));
    assert_eq!(Meters::make(f64::NAN).try_into_i64(), Err(()));

    let total: Meters = [width, width].iter().sum();
    assert_eq!(format!("{total:e}"), "5e0");
}
```

All three take the integral configuration (`domain`, `error_msg`, `friend`, `without`, `produce`, `tree`, and
`overlay` with `int`, `point`, `checked`, `unsafe`, and the features of floats) and add `math`. Ranges, listed values,
and multiples in a float `domain` reject NaN; their complements admit it (`!{0.5}`). There is no `>`: `0.0.. & !{0.0}`
accepts the positive values and compiles to `> 0.0`.

The catches:

- An `ieee_float` that can hold NaN (`domain = !{0.5}`, callbacks alone, no domain) or both zeros (`0.0..=1.0`) has no
  `Eq`, `Ord`, or `Hash`, and neither has one with a public value field. `PartialEq` and `PartialOrd` stay.
- `Sum` and `Product` fold raw values like `f64`'s own implementations and validate once, at the end. An empty sum is
  `+0.0` and an empty product `1.0`.
- There are no bitwise operations, `non_zero` storage, `Step`, or circular, delta, sequential, and wrapping overlays.
  `Math` friends grant arithmetic and `Make` only. Primitive `Make` friends convert with `as` and may round; `Rel` and
  `Math` friends must convert exactly. `Within` friends take only exact sources: the same float kind, `f32` into `f64`,
  and integers every value of which is exact (see [Proven friendship](#proven-friendship-within)); `f64` into `f32` and
  float `Rescale` are rejected, as a linear map rounds. The `unsafe` overlay decides only whether the type vouches for
  its published domain; all other generated float code is always safe.
- `Neg`, `abs`, `signum`, and `min`, `max`, and `clamp` skip validation when the domain makes the result valid by
  construction (`-1.0..=1.0` for `Neg` and `signum`; also `0.0..` for `abs`; for `min`, `max`, and `clamp`, a domain
  that admits NaN of both signs or of neither), and under `checked` they exist only then (`clamp` never, as `core`'s
  panics on unordered bounds). Signed integers get `Neg` and `signum` the same way; unsigned integers have no `Neg`.
- Integers convert to floats: `into_f64` where every value is exact, `try_into_f32` (and the like) otherwise, which
  rejects rounding.
- `floor`, `sqrt`, and friends are not in stable `core`. `math = std` enables them in domains and as methods through
  `std`; `math = core` uses the nightly `core::f64::math` instead (no_std, typekin's `nightly` feature, and
  `#![feature(core_float_math)]`). Divisors such as `mul(0.25)` must be exactly representable; `mul(0.1)` is an error.

## Text: `#[typekin::text]`

A `String` that passed a check is still a `String`: the next function cannot tell that it did, and one `push_str` can
break the rule. A text type is validated when it is created and again after every edit, and it allocates only when its
owner's operation does.

`text` creates a validated text newtype. Its field is the owner, written unqualified, and decides what the text can do:

- `String`: everything below, plus `try_from_str`, `FromStr`, `TryFrom<&str>`, `TryFrom<String>`, Serde's `Deserialize`,
  `capacity`, `map`, `+`, and the checked edits (`try_push` … `try_pop`).
- `Box<str>` and `Arc<str>` (in scope from `std::sync` or `alloc::sync`): `try_from_str`, `FromStr`, `TryFrom<&str>`,
  `TryFrom<String>`, and `Deserialize`, but no edits; an `Arc<str>` clone shares the allocation.
- `&'static str`: `Copy`, and a `const` `try_make`, so `lit!` can build it; no `FromStr`, `try_from_str`,
  `TryFrom<&str>`, `TryFrom<String>`, or `Deserialize`, since the input does not live for `'static`.

Every owner has `try_make(owner)`, `into_inner`, `as_str`, `len`, `Deref<Target = str>`, `Eq`, `Ord`, `PartialEq<str>`
and `PartialEq<&str>` (`name == "abc"`), `Hash`, and friends. `raw()` lends a `String`, `Box<str>`, or `Arc<str>` text's
`&str`, and gives a `&'static str` text's `&'static str` by value (`const`, so it works in constants). What an owner
cannot have is left out, and asking for it (`overlay = from_str`) is an error. By default (`std = true`), generated
paths use `::std`; set `std = false` to use `::alloc`, with the allocator crate in scope. Unlike other types, `Display`
is generated by default for `text`; use `without = display` to opt out.

`try_insert`, `try_insert_str`, `try_replace_range`, `try_truncate`, and `try_remove` panic as `String`'s methods do on
an index outside the text or inside a character. Beside its features, text takes the overlay `unsafe`. It decides only
whether the type vouches for its published domain, the one `unsafe` text code can hold (see
[Proofs between types](#proofs-between-types)). Text friends are described under
[`friend` and `mapped`](#friend-and-mapped).

```rust
extern crate alloc;

use alloc::string::String;
use typekin::prelude::*;

#[typekin::text(
    std = false,
    domain = {"draft", "news", "medical-news"},
    // `domain = self::some_fn(_)` is the alternative to literal membership.
)]
struct Tag(String);

fn main() {
    let draft = Tag::try_from_str("draft").unwrap();
    let news = draft
        .map(|it| it.replace_range(.., "news"))
        .unwrap();
    let medical_news = news
        .clone()
        .map(|it| it.insert_str(0, "medical-"))
        .unwrap();
    assert_eq!(news.as_str(), "news");
    assert_eq!(medical_news.as_str(), "medical-news");

    let draft_news = news
        .map(|it| it.insert_str(0, "draft-"));
    assert!(draft_news.is_err()); // There is no "draft-news" in allow-list.
}
```

Besides `domain`, text takes declarative constraints: `len = RANGE` bounds the byte length, `chars = [..]` lists the
only characters allowed, `forbid = [..]` the characters never allowed except those `allow = [..]` lists, and
`case = lower | upper` rejects ASCII letters of the other case. A member is a `char` literal or a `char::is_ascii_*`
class without `is_` (`ascii_alphanumeric`). They combine with functions in the `domain`, check in one pass without
allocating. `parsed = T` validates with `T::from_str` and generates `parsed()`, which parses again: the layout stays the
owner.

```rust
use std::net::SocketAddr;

#[typekin::text(len = 3..=30, chars = [ascii_alphanumeric, ' ', '-', '_'])]
pub struct DisplayName(String);

#[typekin::text(domain = {"draft", "final"})]
pub struct Stage(&'static str);

#[typekin::text(parsed = SocketAddr)]
pub struct BindAddress(Box<str>);

const DRAFT: Stage = typekin::lit!("draft" as Stage);

fn main() {
    assert!(DisplayName::try_from_str("Ada!").is_err());
    assert_eq!(DisplayName::try_from_str("Ada Lovelace").unwrap().as_str(), "Ada Lovelace");
    assert_eq!(DRAFT.raw(), "draft");

    let bind: BindAddress = "127.0.0.1:8080".parse().unwrap();
    let address: SocketAddr = bind.parsed();
    assert_eq!(address.port(), 8080);
}
```

The catches:

- Prefer an enum for a known set of values: `domain = {"draft", "final"}` on a `String` still allocates, and a typo in a
  match arm compiles.
- A `domain` of literals lists every value and excludes functions, the declarative constraints, and `parsed`.
- A failure message names the key, never its characters (`DisplayName: character not allowed by chars`); with
  `overlay = error`, the error's `Display` appends the first rejected character or the length found.
- `parsed()` panics when a text its `FromStr` once accepted no longer parses, so `T::from_str` must be deterministic.
  `parsed` beside a `&'static str` owner's `const` `try_make` is an error.

## Bitflag: `#[typekin::bitflag]`

Flags kept in a bare integer have no names: `mode & 0b100` does not say which flag bit 2 is, and the set prints as a
number.

Apply `bitflag` to a unit enum with an integral `repr`. It generates the enum, a `{Enum}Value` type that represents
combined or unknown bits, and flag/value helpers such as `name()`, `items()`, `from_name()`, and `contains()`. It is
modeled after [bitflags](https://crates.io/crates/bitflags), but with a different implementation.

`konst` is on by default. `value_name` names the generated value type, which takes the enum's visibility. The enum
always derives `Clone` and `Copy`. The value type is a set, not a number: it has no `Neg`, even for a signed `repr` (the
complement of a set of flags is `!`), no `+`, `-`, `*`, `/`, or `%`, no conversions to `f32` or `f64`, and of the
`core_*` groups only `core_bits`; the bitwise operators and shifts stay. Its methods have one name each, the `bitflags`
crate's where it has one: `all`, `union`, `intersection`, `difference`, `symmetric_difference`, `intersects`,
`insert`/`remove`/`toggle`, `truncate`, and the by-value `inserted`/`removed`/`toggled`/`truncated`.

The enum takes the features `debug`, `display`, `error`, `hash`, and `konst`, and the overlay `unsafe`, which also
covers its value type (see [Generated `unsafe` code](#generated-unsafe-code)). `display` and `konst` are for both types,
and `error` is for the value type. Everything else about the value
type is set in `integral = [...]`, where `without` has the last word for it.

### Example

```rust
use typekin::prelude::*;

#[typekin::bitflag(repr = u8, overlay = display)]
pub enum Perm {
    None = 0,
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

fn main() {
    let rw = Perm::Read.inserted(Perm::Write);

    assert_eq!(rw.raw(), 0b011);
    assert!(rw.contains(Perm::Read));
    assert!(rw.contains(Perm::Write));
    assert!(!rw.contains(Perm::Exec));

    assert_eq!(Perm::from_name("Exec"), Some(Perm::Exec));
    assert_eq!(Perm::Read.name(), "Read");

    let names: Vec<_> = rw.iter_known_flags().map(Perm::name).collect();
    assert_eq!(names, vec!["Read", "Write"]);

    let raw = PermValue::try_make(0b111).unwrap();
    assert!(raw.contains(Perm::Exec));

    let mixed = PermValue::from_bits_retain(0b1011);
    assert_eq!(PermValue::from_bits(0b1011), None);
    assert_eq!(mixed.raw(), 0b1011);
    assert_eq!(PermValue::from_bits_truncate(0b1011).raw(), 0b0011);
    assert_eq!(mixed.to_string(), "Read | Write | 0x8");
    assert_eq!("Read | Write | 0x8".parse::<PermValue>(), Ok(mixed));
    assert_eq!(PermValue::Read.into_flag(), Ok(Perm::Read));
    assert_eq!(mixed.into_flag(), Err(mixed));
}
```

- Text and iteration follow `bitflags`: a flag is named while it intersects what is left, so overlapping multi-bit flags
  all appear, and a zero-valued flag (`None` above) is never yielded or printed.
- With a nested `integral = [domain = ..]`, every variant must lie in the domain; `cargo check` reports one that does
  not. Masks such as `known_bits` read a raw constant and never validate, and `from_bits_truncate` clears unknown bits
  before it validates.
- Parse and Serde failures use the type's message (`Perm: unknown flag name: Delete`).

## Packed records: `#[typekin::packed]`

A header packed by hand is shifts and masks, such as `(id as u32) << 24 | (state as u32) << 16`. A shift that is off by
one, or a value that is one bit too wide, overwrites the neighboring field without an error.

Apply `packed` to a struct with named fields to store it as one transparent unsigned integer. Each field takes a bit
window, bit 0 being the least significant, and keeps its own type:

```rust
#[typekin::integral(domain = 1..)]
pub struct PageId(u8);

#[typekin::integral(domain = ..64)]
pub struct Version(u8);

#[typekin::bitflag(repr = u8)]
pub enum PageState {
    Dirty = 0b01,
    Pinned = 0b10,
}

#[typekin::packed(repr = u32, overlay = non_zero)]
pub struct PageHeader {
    /// Page number; 0 is reserved.
    #[bits(24..32)]
    pub id: PageId,
    #[bits(16..24)]
    pub state: PageStateValue,
    #[bits(10..16)] // 6 bits: `..64` is proven to fit.
    pub version: Version,
    #[bit(9)]
    pub sealed: bool,
    // Bit 8 is unclaimed: always zero.
    #[bits(0..8)]
    pub data: u8,
}

fn main() {
    let id = PageId::try_make(5).unwrap();
    let version = Version::try_make(42).unwrap();

    // Infallible: every field type is proven to fit.
    let header = PageHeader::make(PageHeaderValues {
        id,
        state: PageState::Dirty.into_value(),
        version,
        sealed: false,
        data: 0xFF,
    });
    let header = header.with_state(PageState::Pinned.into_value());
    let PageHeaderValues { data, .. } = header.fields();
    assert_eq!(header.id().raw(), 5);
    assert_eq!(data, 0xFF);

    assert!(PageHeader::try_make(0x0000_00FF).is_err()); // `id` bits are 0.
    assert!(PageHeader::try_make(0x0100_0100).is_err()); // Bit 8 is set.
    assert_eq!(size_of::<Option<PageHeader>>(), 4);
}
```

A field is `bool` (exactly one bit), a fixed-width primitive integer (exactly its own width), or a typekin integer type:
an integer-backed type, a bitflag value type, or another packed record, which fits any window that holds its highest
claimed bit. The window holds the low bits of the field's raw value; signed raw types are sign-extended on read. Windows
may not overlap, and field docs and visibility carry over to the accessors.

- `make` takes the generated `{Type}Values` struct (`value_name` renames it), `fields` returns it, and every field gets
  a getter and a `with_{field}` setter. rustc proves during `cargo check` that every value of a field's type fits its
  window. A field whose type does not vouch for its domain (the default, without the `unsafe` overlay) is masked to its
  window and the record validated in release builds, panicking as `try_make` rejects. If every field's type vouches (see
  [Proofs between types](#proofs-between-types)), they validate nothing, and only debug builds `debug_assert!` the
  record.
- A type that may not fit is a compile error naming the least counterexample, never a mask: `domain = ..=64` on
  `Version` above fails with `Version does not fit bits 10..16 of PageHeader: value needs more than 6 bits: 64`, at the
  field. A window wider than the field's raw type is an error too, and so is a field type that is no primitive (a
  `core::primitive::u8` path counts) or typekin integer type, such as a plain enum or a type alias.
- Unclaimed bits are always zero, so the representation is canonical and `PartialEq`, `Eq`, and `Hash` compare the raw
  value. Raw ingress (`try_make`, Serde) rejects a set unclaimed bit and any field bits the field's `try_make` rejects.
- Getters re-check through the field's `try_make`. When the window implies the domain (`Version`), optimization removes
  the check; otherwise (`PageId`'s `1..` in 8 bits) one compare and a cold, unreachable panic remain.
- `overlay = non_zero` stores the record as `NonZero` once rustc proves that some typekin field excludes zero. The
  feature `ordering` orders by the raw value and `serde` (de)serializes it. `without = debug`, `equality`, and
  `values_struct` remove those items.
- There are no operators or conversions besides `raw`. Beside its features, it takes the overlay `unsafe`, which lets
  the record vouch for its published domain (see [Proofs between types](#proofs-between-types)), its one `unsafe`.
  Whether `make` and the setters validate depends on the overlays of the field types, not on the record's.
- Unless `without = konst`, the accessors are `const`, so each typekin field type needs a const `try_make`; a field
  declared with `without = konst` needs `without = konst` on the record too.

## Generics and marker trees

Type parameters and marker types tell apart values that share a representation, such as the two directions of a
connection.

### Generic integral identities

```rust
#[typekin::integral]
struct Tagged<'a, T: ?Sized = (), const SPACE: u8 = 7>(u32)
where
    T: 'a;

fn main() {
    let value = Tagged::<'static, str, 7>::make(42);
    let copied = value;
    assert_eq!(copied.raw(), value.raw());
    assert_eq!(core::mem::size_of_val(&value), core::mem::size_of::<u32>());
}
```

Integral declarations accept lifetimes, types, and const parameters, preserving their attributes, bounds, defaults, and
`where` clauses. The source must still have exactly one concrete primitive integer field, not a generic numeric field.
For generic declarations that field must be private: Typekin appends one private `core::marker::PhantomData` tuple field
per parameter, in declaration order, so direct tuple construction has a different arity. Use `make`, `try_make`, or `of`
rather than the tuple constructor.

Lifetime markers use `PhantomData<&'a ()>`, type markers use
`PhantomData<(fn(PhantomData<T>) -> PhantomData<T>, PhantomData<T>)>`, and const parameters use private marker types
with the declared const type. Const-parameter types requiring nightly features need those gates in the consumer.

Type markers have Rust's normal ownership, drop-check, `Send`, and `Sync` behavior, but they are invariant: Rust never
converts `Tagged<A>` to `Tagged<B>`, even where it converts `A` to `B`. The domain can depend on the type parameter, so
a value checked for `A` may be invalid for `B`. The catch: a `Tagged<&'static str>` is not accepted where a
`Tagged<&'a str>` is expected either.

The generated `Copy` and `Clone` impls, which every integer-backed and float-backed type has, do not require marker
types to implement either trait; user-written bounds still apply. Formatting, hashing, parsing, and Serde likewise
operate only on the numeric value.

Markers add no runtime state, size, alignment, allocation, or wire data. Storage selection still affects only field
zero, and `raw()` returns the primitive even with `NonZero` storage. Friendship protocols and operators retain all
generic arguments, so a friend of one instantiation is not implicitly a friend of another. Non-generic declarations
acquire no marker fields. This generic support is specific to `integral` and the float macros, not `text`, standalone
`friend`, `bitflag`, or `packed`.

### Embedded marker trees

`integral`, the float macros, `bitflag`, and `text` accept `tree = NODE` for one root node or `tree = [NODE, ...]` for
several. `NODE` uses `tree`'s node grammar. An embedded tree creates a private `MarkerTreeRoot` seal in a hidden
generated module and re-exports its nodes beside the annotated type, so the nodes can be used in the rest of the
enclosing module while remaining sealed.

Omitted root-node visibility inherits the annotated type's visibility; omitted descendants inherit their parent.
Explicit visibility overrides that rule.

```rust
#[typekin::integral(
    tree = Direction {
        In,
        pub(crate) Out,
    },
)]
pub struct PacketNumber<D: Direction>(u32);
```

## Serde

Use `overlay = serde` on `integral`, the float macros, `text`, or `packed` to generate `Serialize` and `Deserialize`,
and `serde = auto | name | value` on `bitflag`. Deserialization applies every configured validator and rejects with the
type's own message, such as `Port: value not in 1..=1023`. No Cargo feature gives a type Serde support by itself.
`overlay = serde` also needs typekin's `facet_serde` feature, which provides the shared code. The consuming crate must
add `serde` directly and apply any desired `cfg` gating to the macro invocation.

Integer-backed and float-backed types and packed records serialize as their raw number, and text-backed types as
strings. Do not also derive the same Serde traits on a type using this option.

## Configuration

A typekin type accepts a key only where it uses it and lets you choose its value; any other key is an error at the key.

### What a type has: `overlay` and `without`

Everything that typekin generates beyond construction and `raw()` is divided into **parts**: one trait, or one group of
methods. Parts that belong together form a **group**. Two keys decide which parts a type has:

- **`overlay`** turns things on. A group there is a *feature*, in the same list as roles such as `sequential`.
- **`without`** leaves things out. It takes groups and single parts.

```rust
#[typekin::integral(
    domain = ..=100,
    overlay = [sequential, display, core_methods],
    without = [number_format, core_bytes],
)]
struct Percent(u8);

fn main() {
    let half = Percent::try_make(50).unwrap();
    assert_eq!(half.to_string(), "50");
    assert_eq!(half.count_ones(), 3);
}
```

These are all groups and parts. "on" and "off" are the defaults, and "—" means that the macro doesn't know the name.
`overlay` takes the names in the first column of the upper half (and `hash` on a `bitflag`). `without` takes every name
that the macro knows, also those of single parts.

| Group or single part | Parts of the group | Integers | Floats | `text` | `bitflag` | `packed` |
| --- | --- | --- | --- | --- | --- | --- |
| `debug` | | on | on | on | on | on |
| `equality` | `partial_eq`, `eq`, `hash` | on | on | on | only `hash`, on | on |
| `ordering` | `partial_ord`, `ord` | on | on | — | — | off |
| `number_format` | `binary`, `octal`, `lower_hex`, `upper_hex`, `lower_exp`, `upper_exp` | on | on, only `lower_exp` and `upper_exp` | — | — | — |
| `from_str` | | on | on | on | — | — |
| `conversions` | `into`, `try_into`, `as_ref` | on | on | — | — | — |
| `bit_access` | | on, unsigned | no | — | — | — |
| `core_methods` | integers: `core_bits`, `core_bytes`, `core_math`; floats: `core_float`, `float_math` | on | on, `float_math` with `math` | — | — | — |
| `sum_ops` | `sum`, `product` | no | on | — | — | — |
| `konst` | | on | on | on | on | on |
| `display` | | off | off | on | off | — |
| `serde` | `serialize`, `deserialize` | off | off | off | — | off |
| `error` | | off | off | off | off | off |
| `primitive_left` | | off | off | — | — | — |
| `core_overflow` | `core_wrapping`, `core_saturating`, `core_overflowing`, `core_strict` | off | no | — | — | — |
| `core_ascii` | | off, only `u8` | no | — | — | — |
| `checked_all` | | off | off | — | — | — |
| `default_or_panic` | | off | off | off | — | — |
| `max_proof_budget` | | off | no | — | — | — |
| `non_zero` | | on if 0 is invalid, only for `without` | no | — | — | off |
| **Only for `without`** | | | | | | |
| `math_ops` | `add`, `sub`, `mul`, `div`, `rem`, `neg` | on | on | — | — | — |
| `bit_ops` | `bit_and`, `bit_or`, `bit_xor`, `not`, `shl`, `shr` | on | no | — | — | — |
| `assign_ops` | `add_assign`, `sub_assign`, `mul_assign`, `div_assign`, `rem_assign`, `bit_and_assign`, `bit_or_assign`, `bit_xor_assign`, `shl_assign`, `shr_assign` | on | on, without the bitwise ones | — | — | — |
| `clamped` | `make_clamped`, `from_f64_clamped` | on | on, only `make_clamped` | — | — | — |
| `map` | | on | on | — | — | — |
| `self_math`, `self_bit` | | on | on, only `self_math` | — | — | — |
| `proven` | | on | no | — | — | — |
| `clone` | | — | — | on | — | — |
| `make_value` | | — | — | — | on | — |
| `values_struct` | | — | — | — | — | on |

- **Names** can also be written like the trait: `LowerHex` is `lower_hex`, and `Add` is `add`.
- **"no"** means that the type can't have it. `without` accepts the name anyway. `overlay` reports an error at the name
  if nothing of a group is left, such as `core_ascii` on a `u16` or `ordering` on a circular type. If only some parts
  are impossible, the type gets the others: an `ieee_float` that can hold NaN has `PartialEq` but not `Eq`. What is only
  on by default is left out silently.
- **Roles** such as `nominal` turn some groups off. Name the group after the role to bring it back.
- **Inside `integral = [...]`** of a bitflag, the names are those of integers, except `konst` and `error`. The value
  type is a set and no number, so it has no arithmetic, no exponent formats, and of the `core_*` groups only
  `core_bits`.
- **`text`** always has `PartialOrd` and `Ord`. So without `partial_eq` or `eq` you have to write that trait yourself.
- **`tree`** has no overlays. Its `without` takes `clone`, `copy`, `debug`, `default`, `partial_eq`, `eq`, `hash`,
  `partial_ord`, and `ord`.

`without` applies after all overlays, wherever you write it, and what it removes stays removed. An operator is removed
with all of its right-hand sides, its assignment, and its `checked_*` form.

**Use `without` with care.** Typekin removes exactly what you name and doesn't check whether the rest still compiles.
`without = partial_eq` leaves `Eq` behind, which needs `PartialEq`, so rustc reports an error at the type. That is fine
if you write `PartialEq` yourself, and this is what `without` is mostly for. To have no equality at all, remove
everything that needs it: `without = [equality, ordering]`. Generated code never calls a part that you can remove, so a
missing part never changes what the other parts do. With the `nightly` feature the other comparisons are `const` impls,
and then your `PartialEq` has to be one too, unless the type has `without = konst`.

```rust
use std::fmt;

#[typekin::integral(without = debug)]
struct Secret(u32);

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str("Secret(..)");
    }
}

fn main() {
    assert_eq!(format!("{:?}", Secret::make(7)), "Secret(..)");
}
```

## Reference: type-wide keys

These settings are policy rather than values: whether generated code may use `unsafe`, how the value is stored, and
which generated items are `const`. One of them involves a Cargo feature of `typekin`, `nightly`, which is off by
default. Cargo unifies features over the dependency graph, so when one crate enables it, it counts for every typekin
type of the build. In a published library, leave it to the application.

### Generated `unsafe` code

By default, generated code contains no `unsafe` at all. The `unsafe` overlay lets the code generated for one type use
it. It changes nothing else, such as arithmetic or the parts of the type, so it combines with any other overlay, in any
position:

```rust
use typekin::prelude::*;

#[typekin::integral(domain = ..=100, overlay = [sequential, unsafe])]
pub struct Percent(u8);

// The same with the macro of that overlay.
#[typekin::sequential(domain = ..=100, overlay = unsafe)]
pub struct Share(u8);

#[typekin::text(len = 1..=8, overlay = unsafe)]
pub struct Tag(&'static str);

fn main() {
    // `None` takes one of the values past 100.
    assert_eq!(size_of::<Option<Percent>>(), size_of::<Percent>());
    // Other types trust these domains without checking a value again.
    assert!(<Percent as IntKin>::DOMAIN.is_vouched());
    assert!(<Tag as TextKin>::DOMAIN.is_vouched());
}
```

`integral`, the float macros, `text`, `packed`, and `bitflag` accept it. Fixed-overlay macros such as `sequential` take
it beside their own overlay.

With the overlay, an integer-backed type or a bitflag's value type uses `unsafe` to save work: where a validation has
run or a proof holds, generated code tells LLVM the domain with `unsafe` (`assert_unchecked` of the hull on reads,
`NonZero::new_unchecked` after validation, `unchecked_add`, `_sub`, and `_mul` for proven operations, `transmute` into
enum and pattern storage), and vouches for its published domain with the `unsafe` `vouched()` builder so other types may
trust it (see [Proofs between types](#proofs-between-types)). Each fact is `debug_assert!`ed first, and typekin's proofs
are verified once in typekin's own tests against an independent evaluator. On text, packed, and float types the overlay
decides only the `vouched()` call.

The catch: a value outside its domain, which only your own `unsafe` code (`transmute`, FFI, `bytemuck`) can build, is
undefined behavior at its first read or construction instead of an invalid but defined value. rustc's `improper_ctypes`
lints do not flag types with enum, `NonZero`, niche, narrow, or pattern storage, so pass the raw primitive across FFI
and call `try_make`. The last line of a validated type's generated documentation names its storage. To keep the
primitive, add the `plain_storage` overlay, and also `without = non_zero` if the domain excludes zero.

A public value field is no boundary: any value can be written into it, so generated code trusts nothing it reads there.
It emits none of these `unsafe` forms, validates every operation result, and publishes the raw type's full range to
`Within` targets.

Generated `unsafe` is visible to rustc's `unsafe_code` lint at the type's name, so a crate with
`#![forbid(unsafe_code)]` cannot use the overlay.

Whoever builds has the last word. The environment variable `TYPEKIN_UNSAFE` holds for every typekin type of the build,
those of your dependencies included:

| `TYPEKIN_UNSAFE`        | Which types use `unsafe`                     | Use it for               |
| ----------------------- | -------------------------------------------- | ------------------------ |
| unset, empty, or `auto` | those with the `unsafe` overlay              | the default              |
| `always_forbidden`      | none, whatever their overlays say            | CI, certification builds |
| `always_required`       | every one, as if all of them had the overlay | performance              |

Set it when you build, or in your workspace's `.cargo/config.toml`:

```toml
[env]
TYPEKIN_UNSAFE = "always_forbidden"
```

Any other value fails the build. Cargo applies `[env]` only to the build at hand, never to crates that depend on yours,
so a published crate cannot impose the variable on its users.

The catches of `always_required`: types whose authors never asked for `unsafe` get the undefined behavior above, the
size of an `Option` can change, a type with a small domain can lose its `AsRef` (`plain_storage` keeps it), and a crate
of your workspace with `#![forbid(unsafe_code)]` that declares typekin types no longer compiles.

A type without `unsafe` costs speed and size: a small domain gets no automatic enum and narrow storage loses its enum,
so `Option<W>` may grow; reads and arithmetic are checked. The type does not vouch, so as a `friend` it is checked like
a `mapped` type, and a packed record with such a field validates at run time. `pattern_storage` has no safe form and is
an error. The facet crate contains no `unsafe`, and `typekin::proof` only declares the `unsafe` `vouched()` builder.

### Storage

When the domain excludes zero, the generated private field uses the matching `core::num::NonZero*` type.
`without = non_zero` opts out of `NonZero*` storage only: it leaves the declared domain and its validation unchanged.

By default, the field is `NonZero` for a domain without zero, and the primitive otherwise. With the `unsafe` overlay, a
private validated field whose domain has one hull at every pointer width, of at most 256 values and narrower than the
raw type, is stored as a generated `{Type}Storage` enum instead, so rustc knows the range; `size_of` is unchanged. A
storage overlay chooses instead. It changes only the storage, so it combines with any other overlay
(`overlay = [sequential, niche_storage]`); of several, the last one wins. Fixed-overlay macros take no storage overlay,
so write such a type with `integral`.

- `plain_storage`: the primitive, or `NonZero` for a domain without zero; never an enum.
- `enum_storage`: the enum, also without the `unsafe` overlay, up to 256 values.
- `narrow_storage`: the narrowest primitive of the same signedness that holds the hull, which changes `size_of`. With
  the `unsafe` overlay, a hull of at most 256 values is an enum over that primitive, so `Option<W>` keeps a niche.
- `niche_storage`: a domain that admits 0 but excludes some other value is stored in `NonZero` with an excluded value
  moved onto 0 (`!raw` when `MAX` is excluded), so `Option<W>` is as large as `W`. Reads decode and writes encode, one
  instruction each.
- `pattern_storage`: the field is a `core::pat::pattern_type!` over the domain's hull, so every value past the hull is a
  niche without decoding. It needs typekin's `nightly` feature, the `unsafe` overlay
  (`overlay = [pattern_storage, unsafe]`), and `#![feature(pattern_types)]` in your crate.

```rust
#[typekin::integral(domain = ..=4_000_000_000, overlay = niche_storage)]
pub struct Reading(u32);

fn main() {
    assert_eq!(Reading::try_make(7).map(Reading::raw), Ok(7));
    assert_eq!(size_of::<Option<Reading>>(), size_of::<u32>());
}
```

`raw()` always returns the declared primitive. `AsRef<raw>` exists only on primitive and `NonZero` storage. Any other
storage, the automatic enum included, has nothing to lend, so the type is without it and keeps its other conversions. If
you need the borrow in every build, add `plain_storage`. The catch of niche and pattern storage: the stored bits are no
longer the value, so a `#[repr(transparent)]` type read through FFI, `transmute`, or `bytemuck` sees `!raw`, and a
stored 0 (niche) or a value past the hull (pattern) is undefined behavior. Bitflag value types take `enum_storage` or
`niche_storage` through `integral = [overlay = ..]`; `narrow_storage` and `pattern_storage` are errors there.

### Const mode

The overlay `konst` lets the generated code run in constants. `integral`, the float macros, `bitflag`, `packed`, and
`text` have it by default, and `without = konst` turns it off. With it, the Cargo feature `nightly` decides how much is
`const`:

| `konst`             | Feature   | What is `const`                                                         |
| ------------------- | --------- | ----------------------------------------------------------------------- |
| `without = konst`   | any       | Reads such as `raw` and `count_ones`, and `make` without a domain.      |
| on, the default     | none      | Everything that Rust 1.101 can evaluate in a constant.                  |
| on                  | `nightly` | Also trait implementations, operators and nightly-only integer methods. |

On a `bitflag`, it belongs on the macro itself and covers the value type too. `integral = [..]` doesn't take it.

The default follows typekin's minimum Rust version, not your compiler. For integral, float, and bitflag, it makes
checked construction, raw value access, and core integer and float methods const. A `checked_op` form is `const` exactly
when its operator is, so it needs the `nightly` feature. For packed records, the default also makes `make`, `fields`,
the getters, and the setters const. For text, it enables const read-only accessors; `nightly` additionally enables
supported owned construction and conversion. The feature also selects the nightly mode (see
[Facet traits](#facet-traits)).

The catch of the `nightly` feature: it counts for every type with `konst` in the build. Each crate that declares one
needs Rust's feature gates, and a type that calls a function that is not `const` needs `without = konst`. These gates
are sufficient for the integral example below:

```rust
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]

#[typekin::integral]
pub struct Counter(u32);

const START: Counter = Counter::make(10);
const NEXT: Counter = START + 1u32;

fn main() { assert_eq!(NEXT.raw(), 11); }
```

`bitflag` needs const iterator support instead of `const_unsigned_bigint_helpers`:

```rust
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(derive_const)]

#[typekin::bitflag(repr = u8)]
enum Permission {
    Read = 0b001,
    Write = 0b010,
}
```

A function in a `domain` that is not a `const fn` needs `without = konst`. `try_make`, `next`, and the methods that
validate their result are then plain functions, while `raw`, `count_ones`, and most other reads stay `const`. A
`bitflag` always checks its named flags at compile time, so a function in its domain must be a `const fn` either way.

```rust
// Not a const fn:
fn is_valid(it: u32) -> bool {
    return it % 2 == 0;
}

#[typekin::integral(without = konst, domain = self::is_valid(_))]
struct Even(u32);

const fn ones(it: Even) -> u32 {
    return it.count_ones();
}
```

### Facet traits

`integral` (and its entry points), the float macros, `text`, `bitflag`, and `packed` implement shared traits from
`typekin::facet`. They use static dispatch and can inline into the caller. Generic code can build and read any of these
types. A declaration expands in one of two modes:

| Mode             | Selected by           | What it is                                                        |
| ---------------- | --------------------- | ----------------------------------------------------------------- |
| Stable (default) | nothing               | Forwards to `typekin::facet` without losing stable const methods. |
| Nightly          | the `nightly` feature | Uses `const` facet traits, unless `without = konst`.                |

Enable `facet_std` for float math, `facet_alloc` for `String` text, and `facet_serde` beside `overlay = serde`. Types in
both modes prove from and befriend each other.

```rust
use typekin::prelude::*;
use typekin::facet::Nominal;

#[typekin::nominal(domain = 1..=1023)]
pub struct Port(u16);

#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

/// Any `u16`-backed type, from text.
fn parse<T: Nominal<Raw=u16>>(text: &str) -> Option<T> {
    return T::try_construct(text.parse().ok()?).ok();
}

fn main() {
    assert_eq!(parse::<Port>("80").map(Port::raw), Some(80));
    assert!(parse::<Port>("0").is_none());
    let half = Percent::try_make(64).unwrap();
    // A trait method, in scope through the prelude:
    assert_eq!(half.checked_add(half), None);
    // Inherent and `const` on stable:
    assert_eq!(half.count_ones(), 1);
}
```

The catch, and the rule that limits it: in the stable mode every function that the default `konst` makes `const` stays
an inherent `const fn`, so sharing costs no constant call. `make`, `try_make`, `raw`, the `core_*` forwards, the
lossless conversions, bit-part access, and a counter's `next` stay where they are. What is not `const` on stable anyway
(`map`, the `checked_*` forms, a text's edits, a bitflag's set algebra) becomes trait methods, which callers bring into
scope with `use typekin::prelude::*`; operators keep their syntax and need no import. The nightly mode moves everything
to `const` facet traits. `typekin::prelude` also brings `IntKin`, `FloatKin`, and `TextKin`.

## Attribute Macro Inventory and Item Requirements

The supported public attribute macros are:

- `#[typekin::integral]`: over a one-field tuple struct whose field is a primitive integer. Generic declarations require
  a private value field.
- `#[typekin::sequential]`, `#[typekin::wrapping]`, `#[typekin::circular]`, `#[typekin::delta]`, `#[typekin::nominal]`,
  `#[typekin::counter]`, `#[typekin::limit]`, and `#[typekin::saturating]`: `integral` with a fixed overlay.
- `#[typekin::normalized_float]`, `#[typekin::ieee_float]`, and `#[typekin::total_float]`: over a one-field tuple struct
  whose field is `f32` or `f64`. Generic declarations require a private value field.
- `#[typekin::point]`: the fixed `point` overlay over either an integer or a float field.
- `#[typekin::bitflag]`: over a non-generic unit enum with an integral `repr`.
- `#[typekin::packed]`: over a non-generic struct with named fields, each carrying one `#[bits(LO..HI)]`,
  `#[bits(LO..=HI)]`, or `#[bit(N)]`, with `repr = u8 | u16 | u32 | u64 | u128`.
- `#[typekin::text]`: over a non-generic one-field tuple struct whose field is an unqualified `String`, `Box<str>`,
  `Arc<str>`, or `&'static str`.
- `#[typekin::tree]`: over an empty, non-generic marker trait; it emits branch traits and zero-sized marker leaves.
- `#[typekin::friend]`: over concrete, non-generic structs, enums, or unions. This is the underlying machinery of other
  macros.

## Workspace crates

| Crate             | Role                                                                                    |
| ----------------- | --------------------------------------------------------------------------------------- |
| `typekin`         | Re-exports the macros, `typekin::proof`, and `typekin::facet`.                          |
| `typekin-macro`   | Implements the procedural macros that turn annotated Rust items into types and APIs.    |
| `typekin-proof`   | Defines domains and checks proofs at compile time.                                      |
| `typekin-facet`   | Provides shared traits and methods for generated types.                                 |
| `typekin-example` | Holds runnable examples and their macro expansions. It cannot be used as a dependency.  |
