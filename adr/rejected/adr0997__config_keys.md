# ADR 0997: Dropped keys (`noun`, `prove`, `with`, `konst`, `error`), overlay bodies, `external`, and literal macros

- Status: Rejected

## Reason for rejection

- `noun` is not critical feature and dropped for simpler code base.
- `prove` is not critical feature and dropped for simpler code base.
- `external` is not critical feature and dropped for simpler code base.
- The generated literal macros, with `lit_name`, `lit_path` and `lit_macro`, are brittle.
- `with` and overlay bodies do the same as overlays. Two ways to turn something on need rules about which one wins.
- The key `konst` does the same as an overlay that is on by default.
- The key `error` does the same as an overlay that is off by default. A free name for the error type is not needed.

## Context

Ten settings of a declaration changed something that already had a good default. `noun` worded messages that name the
type. `prove` turned a proof that typekin attempts anyway into a demand. `without = external` replaced the shared
methods with generated ones. `lit_name`, `lit_path` and `lit_macro` configured a macro that each type generated for its
literals. `with` turned single flags on, and an overlay could have a body with flags of its own. `konst` was a key with
`true` or `false`, and `error` named the error type. Each worked and was tested. Most of them also reached into most
macro families or emitters, so every change to messages, operators or friends had to consider it.

## `noun`

`noun = "words"` replaced the name of the type in failure messages. It stood beside `error_msg`, then called `message`,
on integers, floats, text, packed records and the root of a bitflag, which forwarded it to its value type:

```rust
#[typekin::integral(domain = 1..=10, noun = "retry limit")]
struct RetryLimit(u8);
```

In the message for a rejected value it replaced the type and the word "value": `retry limit not in 1..=10` instead of
`RetryLimit: value not in 1..=10`. In every other message it replaced only the type, as in
`retry limit: operation result not in 1..=10`, and the generated literal macro used it too. The words were a string
literal, not empty, without a quote or a backtick. Where `message` was also given, it worded the rejected value and
`noun` the other messages.

It is not critical feature and dropped for simpler code base. `error_msg` words the one failure that users of an
application see: the rejection of their input. The other messages report a mistake in the program, where the name of the
type helps more than a description. Keeping both needed two kinds of wording in every message and a rule for which one
wins.

## `prove`

`prove = OP` or `prove = [OP, ...]` listed operations of an integer type that had to be proven closed over the domain
(ADR 0005). An operation was named by its `core::ops` method, with the type of another right-hand side in parentheses,
or by an integer method such as `midpoint`:

```rust
#[typekin::integral(domain = ..=100, prove = [div, rem, midpoint])]
struct Percent(u8);
```

Three things followed from the list:

- **A missing proof was an error.** With `add` in the list, the declaration above failed with a counterexample:
  `1 + 100 = 101 is outside ..=100`. To find one, typekin searched for operands that refute the claim and explained
  which part of the domain stood in the way.
- **The proof got more work.** Each listed operation could compare 256 pairs of operand parts instead of 64, as
  `max_proof_budget` allows for all operations.
- **Functions of the author could take part.** A function in a domain is opaque to typekin. For a listed operation,
  rustc tried every pair of valid operands in a hidden constant, where there were at most 256 values to try. A result
  that the function rejected stopped the build. Otherwise the operation skipped its check.

The list was an error beside `without = proven`, under `checked`, without a domain, and for an operation that the type
does not have.

It is not critical feature and dropped for simpler code base. The key had to say nothing that `domain` does not say
already: a function there has a path, so typekin knows which part of the domain is a function and which part is a plain
set. The proofs themselves stay, all of them automatic: the symbolic ones for sets, and the ones over the author's
functions, which rustc decides by trying every value (ADR 0005). `without = proven` turns them off.

What is lost is the demand. No setting turns a missing proof into a build error with a counterexample, so nothing tells
the author when an operation stops being closed. And the larger budget is a choice for the whole type, not for one
operation. In return the search for counterexamples and their rendering are gone.

## `external`

`external` was a flag of every family, on by default. It meant that the type takes its behavior from the traits of
`typekin-facet`. `without = external` selected a third expansion mode, the inline mode:

```rust
#[typekin::integral(domain = ..=100, without = external)]
struct Percent(u8);
```

Everything was then generated for that one type: its methods, the bodies of its operators, a friend protocol of its own
with private traits, `map`, the counter, the iterators and the text grammar of a bitflag, and the bodies of its Serde
impls. The expansion named no item of `typekin-facet`. The crate could turn off typekin's Cargo feature `facet`, which
was on by default, and then needed only `typekin-proof` at compile time. All methods were inherent, so no caller had to
import the prelude. A `checked_*` method existed only where the operation could fail or `checked_all` asked for it,
while the shared traits always provide it. Generic code could not use such a type through the facet traits. Proofs
worked across all modes, since every type published its domain in the same way (ADR 0026).

It is not critical feature and dropped for simpler code base. The mode saved a dependency that has no cost at runtime,
and it was the slower one to compile (ADR 0041). To keep it, almost every emitter needed a second form, every release
had to prove that both forms behave alike, and the assembly tests compared each of them with handwritten code. The
methods that the stable mode keeps inherent for the sake of constant calls are not affected.

## The generated literal macros

Every type with a domain and a constant check generated a macro of its own, named after the type in snake case. It built
a value from a constant and checked it at compile time:

```rust
#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);

const HTTPS: Port = port!(443);
let bad = port!(0); // error: Port: literal not in 1..=1023: 0
```

`port!(443)` checked in a `const` item and `port!(const 443)` in a `const` block. A generic type took its arguments in
brackets, as in `packet!([Out]: 7)`. For text, the check returned a proof with the checked `&'static str`, and a second
function built the value from it, so the macro also worked for `String`, `Box<str>` and `Arc<str>`. Three settings
configured it:

- **`with = lit_macro` and `without = lit_macro`** turned the macro on or off. It was on by default for integers, floats
  and bitflag value types with a domain and a constant `try_make`, and for texts that typekin could check without
  calling a function of the author. `with` asked for it elsewhere: without a domain, or for a text with functions, which
  then had to be `const fn`. It was an error where no constant check existed: with `konst = false`, with `parsed`, and
  for a bitflag value type written by hand.
- **`lit_name = name`** gave the macro another name. A name that is a keyword of Rust, or that of a macro which works
  without an import, was an error, and so was `lit_name` for a type without the macro.
- **`lit_path = crate::net::Port`** told the macro the path of its type. The macro then wrote that path instead of the
  bare name, and a constant beside the type proved that the path named this type. The path had to start at `crate` and
  could not have generic arguments.

They are brittle. The settings and most of the code existed only to contain problems that the design itself made:

- **The name of the macro comes from the name of the type.** So it can be a keyword (`Ref` gives `ref!`) or hide a macro
  of Rust (`Line` gives `line!`). `lit_name` existed only for that, together with a list of all keywords and a list of
  all such macros, which have to follow every new version of Rust.
- **A call needs both the macro and the type in scope.** The macro wrote the bare name `Port`. If another type of that
  name was in scope at the call, the macro found the wrong one and would have checked the wrong rule. As a guard, each
  type published a hash of its name and its position in the source, and each call compared it. Every published domain
  carried this hash, though no proof used it. `lit_path` was the way around the import.
- **A public macro is exported at the root of the crate**, where the names of all modules meet. So it was exported under
  a long name with the same hash and then re-exported beside the type. Two types from one `macro_rules!` call have the
  same name and the same position, so they even got the same export name. That was an error which asked for `lit_path`,
  since its long name was made from the path.
- **Text needed a public door into private code.** The macro ran in the caller's code but had to reach the check and the
  builder of a private helper type. So each such text type had a hidden public constant that gave access to it.

`typekin::lit!(443 as Port)` has none of these problems, because the call names the type. It needs one hidden function
for each type, and no setting. What is lost: an error no longer shows the written value, only the domain, and a
`String`, `Box<str>` or `Arc<str>` text cannot be checked at compile time.

## `with`

`with = FLAG` or `with = [FLAG, ...]` turned parts of a type on, one by one. It was the counterpart of `without`, and
every family took it, each with its own flags:

```rust
#[typekin::integral(
    overlay = sequential,
    with = [display, serde, core_bits],
    without = [fmt_binary, fmt_octal],
)]
struct Ticket(u32);
```

A flag was one trait or one table of methods. `fmt_binary`, `fmt_octal`, `fmt_hex_lower`, `fmt_hex_upper`,
`fmt_exp_lower` and `fmt_exp_upper` were six flags, and so were `core_wrapping` and its three siblings. `assign` covered
all assignment operators. Operators, `map` and the clamping constructors had flags too, but no setting could name them:
only overlays decided about those.

`with` and `without` on the type were the last layer, above all overlays. So `with = core_bits` won against
`sequential`, which turns it off, in whatever order they were written. Around this grew a set of rules:

- **The same flag in both keys was an error**, and so was a flag that was there twice.
- **An explicit `with` was a demand.** If the type could not have the flag, the macro reported it at the flag. A flag
  that was only on by default was dropped silently. To tell the two apart, every layer had to remember which flags the
  author had written and where, and whether a later overlay had replaced that.
- **Flags could need each other.** `ord` needed `eq` and `partial_ord`. Removing `partial_eq` also removed the other
  comparisons, unless `with` asked for one of them, which was then an error.
- **Some flags were an error in every case.** `with = non_zero` asked for something that only the domain decides, and
  `with = assign` was an error for a type without a fitting operator.
- **`with = as_ref` changed the storage.** In a build that permitted `unsafe` for every type, a type with a small domain
  that did not permit it itself kept its primitive if it asked for the borrow. It was an error if the type permitted
  `unsafe` (ADR 0012).

`overlay = [sequential, display, serde, core_methods]` says the same. Overlays already had an order in which the last
one wins, so turning something on needs no second mechanism and no rule between the two. What is lost is precision:
`core_methods` also turns on `core_bytes` and `core_math`. `without` can name both.

## Overlay bodies

An overlay could have braces after its name, with `with` and `without` for that overlay alone:

```rust
#[typekin::integral(overlay = [int { with = core_wrapping }, point { without = self_math }])]
struct Mark(u32);

#[typekin::sequential(overlay = sequential { with = display })]
struct Ticket(u32);
```

The body belonged to the layer of its overlay. Its flags applied after the overlay's own settings and before the next
overlay. So in the first example `point` turned `core_wrapping` off again, although the body before it had asked for it.
That was no error, since a later layer had decided. The same flag on the type itself would have won. An empty body was
allowed and meant nothing. A macro with a fixed overlay, such as `sequential`, accepted its own name again only so that
it could have a body. `unsafe` took none on text, packed records and bitflags, which needed an error message of its own.

No overlay had a setting of its own: every body consisted of `with` and `without`. So a body never said anything that
the list could not say. `[int, core_overflow, point]` has the same order and the same result. Without bodies, each flag
has one place where it is turned on, and `without` has one place and one time.

## The key `konst`

`konst = true` or `konst = false` said whether the generated code can run in constants (ADR 0010). `true` was the
default. Integers, floats, text, packed records and the root of a bitflag took it, and the root's value counted for the
value type too:

```rust
#[typekin::integral(konst = false, domain = self::is_valid(_), without = debug)]
struct Even(u32);
```

What it decided has not changed. Only the spelling has: `without = konst` is the old `false`, and `overlay = konst` is
the old `true`, which nobody has to write. The key asked a yes-or-no question about the whole type, and `overlay` and
`without` are already the place for such questions. As a key it was the only one of them with its own words for on and
off, and a declaration that left out two things named them in two places.

In `integral = [..]` of a bitflag the key was an error, and the name is still one there, in `overlay` and in `without`.

## The key `error`

`error = Name` generated an error type with that name. `error = ()` was the default: the rejected value, or `()`.
Integers, floats, text and packed records took it, and for the value type of a bitflag it stood in `integral = [..]`:

```rust
#[typekin::integral(domain = ..=100, error = TooHigh)]
struct Percent(u8);

#[typekin::bitflag(repr = u8, message = "unknown access", integral = [domain = ..=3, error = AccessError])]
enum Access {
    Read = 1,
    Write = 2,
}
```

The name was one identifier. A path or another type was an error, and so was a name that already existed beside the
type, such as `PercentParseError`, one that started with `__` or with a lowercase letter, or the same name as
`value_name`. Almost every declaration in typekin's own tests and examples chose the name of the type with `Error`
behind it.

`overlay = error` generates the same type, and its name always is `{Type}Error`. So the key was one more way to turn a
part on, with a name that nobody needed to choose. What is lost is that choice: an author who wants `TooHigh` writes
`type TooHigh = PercentError;`, but documentation and compiler messages show `PercentError`. The error of a bitflag's
value type is `AccessValueError`, and the overlay stands on the enum, beside the wording.

`message` is not gone. It is called `error_msg` now, because the overlay and the wording belong to one topic.

## Consequences

`facet` is no longer a Cargo feature either: `typekin-facet` is always a dependency of `typekin`. `facet_std`,
`facet_alloc` and `facet_serde` stay, because they decide which parts of `std`, `alloc` and Serde the traits use. A
declaration that wrote one of these settings gets the same error as for any unknown name.
