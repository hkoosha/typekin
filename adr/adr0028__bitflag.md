# ADR 0028: Bitflag

- Status: Accepted (implemented); the 2026-12-17 revision (extremes in the published domain, ADR 0023): Accepted (not
  yet implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-17: `MIN`, `MAX`, `DOMAIN` leave the value type)
- Related: `typekin-macros/src/bitflag.rs` (`Cfg`, `parse_integral`, `Maker::override_nested`, `BitFlag`,
  `BitflagName`), `typekin-macros/src/zmachinery/zz_methods_bitflag.rs` (`FlagSite`, `EnumSite`, the text grammar),
  `typekin-macros/src/zmachinery/zz_friend.rs` (`BITFLAG_ROOT`), `typekin-macros/src/zmachinery/zz_lib.rs`
  (`check_attributes`, `REJECTIONS`), `typekin-macros/examples/my_flag.rs`,
  `typekin-macros/src/ztests/e2e/test_bitflag.rs`, `typekin-macros/src/ztests/unit/t_bitflag.rs`, PHILOSOPHY.md
  "Bitflags Follow an Established Text Model"; ADR 0007, ADR 0008, ADR 0010, ADR 0012, ADR 0013, ADR 0014, ADR 0021, ADR
  0022, ADR 0023, ADR 0024, ADR 0026, ADR 0027, ADR 0034, ADR 0037, ADR 0038

## Context

`#[typekin::bitflag]` turns a unit enum into a flag set. It has to decide the type shape, how the integer width is
chosen, which friendship and integral features apply to flags, and how values print and parse.

## Decision

### Shape

``` rust
#[typekin::bitflag(repr = u8, with = [display])]
pub enum Perm {
    None = 0,
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

let rw = Perm::Read.inserted(Perm::Write);
let mixed = PermValue::from_bits_retain(0b1011);
assert_eq!(mixed.to_string(), "Read | Write | 0x8");
assert_eq!(PermValue::from_bits(0b1011), None);
assert_eq!(PermValue::from_bits_truncate(0b1011).raw(), 0b0011);
```

- The item is a non-generic enum with unit variants, at least one ("a bitflag needs at least one variant"). The enum
  holds the flags; a separate value type, `{Enum}Value` (`value_name = Name` chooses another name), holds a set:
  combined or unknown bits. The value type gets one named `const` per variant, built through `_or_panic`; with
  validation, a `const _` per variant evaluates it, so `cargo check` rejects a flag the nested validation excludes. A
  variant named like a constant the value type gets is an error at the variant: the published `Within` constants (ADR
  0026) and `BITS` with an inline `core_bits`. (`MIN`, `MAX`, and `DOMAIN` collided under `domain_consts` until
  2026-12-17; they now live in the published domain, ADR 0023.)
- **`repr = T` is required**, with no default. Typekin writes the enum's `#[repr(T)]`; a `#[repr(..)]` on the enum is an
  error at that attribute ("typekin writes the item's `#[repr]`"), as on every typekin item (ADR 0022).
- The enum always derives `Clone`, `Copy`, and the comparisons (`Clone` and the comparisons by `derive_const` where
  `konst` makes them `const`), and by default `Hash` and `Debug` (flags `hash`, `debug`); it may derive one of those two
  itself only where the flag is off (ADR 0022). Its functions: `name`, `items`, `from_name`, `raw`, and `into_value`.
- The value type is declared by typekin (`make_value`, on) with its integral impls, and is `#[repr(transparent)]` like
  every wrapper (ADR 0022). `without = make_value` lets the user declare it (typekin then adds no derive to it). The
  value type, its errors, and its parse error take the enum's visibility (re-anchored for the hidden module, ADR 0013):
  a private enum's set of flags is no more visible than the enum.
- The value type's methods, one name each, the `bitflags` crate's where it has one: `bits`, `from_bits`,
  `from_bits_truncate`, `from_bits_retain`, `empty`, `all`, `all_unknown`, `is_empty`, `is_all`,
  `is_exactly_all_known_bits`, `contains`/`contains_all`, `intersects`, `insert`/`inserted`, `remove`/`removed`,
  `toggle`/`toggled`, `set`, `truncate`/`truncated`, `clear`, `difference`, `union`, `intersection`,
  `symmetric_difference`, `complement`/`complemented`, `from_name`, `into_flag`, the known/unknown bit splits
  (`known_bits`, `unknown_bits`, `into_known_bits`, `into_unknown_bits`, `contains_unknown_bits`,
  `try_as_known_bits_only`), and the name and flag iterators. The masks, queries, and iterators read raw bits, the
  variants' union (`KNOWN`; the facet crate's `FlagSet::ALL`), and never build `all()`, which the nested validation may
  reject. `from_bits` rejects unknown bits and `from_bits_truncate` clears them, each before validating; only what
  builds a value validates, and only that carries `#[track_caller]`.
- `union`, `intersection`, and `symmetric_difference` stay stable `const fn`s beside the bitwise operators, an exception
  to the rule that an operator has no inherent duplicate besides its checked form (ADR 0021): the operator traits are
  `const` only on nightly.
- The root is hidden (ADR 0013), and the re-exports cover both the enum and the value type. An embedded `tree` is
  accepted at the root.

### The nested integral configuration

- The value type is an integral wrapper configured by `integral = [..]`. Omitting it resolves exactly like
  `integral = []`: one path, so the value type and `packed` (which embeds integral the same way) see one meaning.
- The nested configuration uses the default overlay only, so neither `checked` nor `step` (ADR 0008, ADR 0014), and
  rejects `produce`, nested trees, `non_zero`, NonZero storage, and any domain that excludes zero: the empty set is 0.
  Wrapper-wide keys (`konst`, `unsafe_code`, `noun`, `message`, `external`, `external_path`) are set on the root, which forwards
  them, and are errors in `integral = [..]`; `error = Name` belongs there, since it configures the value type.
- **No `Neg`**, whatever the sign of `repr`: two's-complement negation has no meaning for a set of flags, whose
  complement is `!`. The nested configuration clears the `Neg` setting of a signed `repr`; operators are settings only
  overlays have a say about, which `with` cannot name (ADR 0014), and the nested configuration takes no overlay, so
  nothing turns it back on.
- **No `+`, `-`, `*`, `/`, or `%`** (nor their assignments) and **no conversions to `f32` or `f64`** (`into_f*`,
  `try_into_f*`, and their `From`/`TryFrom` impls): a set of flags is no number. The nested configuration clears those
  presets beside `Neg`, so a `Math` friend in `integral = [..]` grants only `Make`, and under `with = external` the value type
  keeps its own `try_into_*` instead of the facet crate's `TryIntoPrim`, which converts to every primitive. The bitwise
  operators and the shifts stay. Of the `core_*` groups the value type keeps only `core_bits`; the others, `core_ascii`
  included, are errors in `integral = [..]`.
- **`Not` is bitflag's own:** `!value` is `complemented()`, masked to the declared flags, instead of integral's bitwise
  `Not`, so `!flags` stays within the declared flags.
- The value type keeps primitive storage unless `integral = [..]` asks for `storage = enum` or `storage = niche` (ADR
  0012). Its published domain carries the extremes as every integral type's does (ADR 0023; until 2026-12-17 inherent
  `MIN`, `MAX`, and `DOMAIN` came only with `with = domain_consts`), and it has no clamping constructors: a set of flags
  has no nearest value (ADR 0027).

### Friends

- **Root friends accept only `Bit`**: they bound the enum's own bit operators
  (`impl<T: FlagBit + FlagSeal> BitAnd<T> for Perm`, one blanket impl, since the enum is never generic and rustc rules
  out overlap with a caller's impl). The root friend list defaults to no capabilities, so a root friend names `-> Bit`:
  one that grants nothing is an error (ADR 0022).
- The enum's `&`, `|`, and `^` combine the variant's bits with the right-hand side's (a variant, or a `Bit` friend's
  conversion) and validate once, on the result, as the value type's operators do: `P::A | P::B` calls a `valid` callback
  once, as `value | P::B` does. The right-hand side alone is not validated, so a friend whose bits a callback rejects
  alone still combines into a result the callback accepts.
- `Make` and `Math` at the root are rejected with a pointer to `integral = [friend = ..]`; so are `Within`, `Rescale`,
  `typekin`, and `via`, which construct. Any other name is an unknown capability. A capability accepted while its code
  is deliberately not generated would be a silent downgrade, so it is an error.
- Value-level capabilities live under `integral = [friend = ..]` and use the integral capabilities, `Within` included
  (ADR 0024). The enum is the value type's `Make` and `Bit` friend.

### Text

- The value type's text follows the `bitflags` retain grammar: names joined by `|`, unknown bits as `0x..` hex, unknown
  bits retained, every bit round-trips, no allocation. `Display` and the flag iterators follow the `bitflags` rule: a
  flag is named while the value holds all of it and the bits not named yet some of it, so a zero flag is never named and
  a flag overlapping named ones is (`A = 1, C = 5`: `5` is `A | C`). `Display` comes from bitflag's `display` flag (or
  the nested `display`), `FromStr` from the nested `from_str`. Under nested `error = Name`, the value's `FromStr::Err`
  is a zero-sized `{Value}ParseError`; the enum's `FromStr` keeps `()`.
- Serde's rejections follow ADR 0007, with what was read appended: an unknown name or raw value of the enum is
  `{Enum}: unknown flag name` or `{Enum}: unknown flag value` (`Failure::FlagName`, `Failure::FlagValue`), text that is
  no names and bits `{Value}: text not {Enum} names and hex bits`, and bits the nested validation rejects the value
  type's ingress message.

### Constness, literal macro, Serde, and facet

- The root's `konst` is the value type's; `konst = read` beside nested callbacks is an error (ADR 0010).
- The value type's literal macro follows ADR 0034; Serde is the root key `serde = auto | name | value` (ADR 0037);
  `with = external` on the root implements the facet crate's flag traits (ADR 0038).

## Evidence

- **Assembly** (ADR 0040; `typekin-macros/src/ztests/e2e/asm_case_flag_ops.rs`, rows `FLAG_OPS_OPERATIONS` and
  `FLAG_OPS_CONTROL_OPERATIONS`, tests `test_flag_ops_asm.rs`): `Grant` (`repr = u8`, `unsafe_code = deny`,
  `integral = [valid = grant_valid]`, the callback `#[inline(never)]` and opaque through `black_box`, so every
  validation stays a call). `Grant::Read | Grant::Write` and `value | Grant::Exec` match hand-written code that calls
  the callback once on the combined bits and panics with the value type's message, at opt-levels 1, 2, 3, s, and z on
  x86-64, and differ at 0. The control, hand-written code that also validates the right-hand variant, differs at 1, 2,
  3, and s (`Expect::DiffEach`). Negative control: before the enum's operators validated once (they built the left
  variant's value, the right-hand side's through `from_bits_retain`, and the set method's result, each validated), the
  enum row failed at 1, 2, 3, s, and z with three calls to the callback
  (`xscript/asm_probe_count/count.py --calls grant_valid`, rustc 1.102.0-nightly (fb83c26bd 2026-12-12),
  `x86_64-unknown-linux-gnu`); `value | variant` already called it once.
- **The value type's surface (cut 2026-12-12).** `xscript/phase8_bench/bench.py --runs 5 --shape bitflag`, method,
  toolchain, and trees as in ADR 0022's Evidence: 200 `#[typekin::bitflag(repr = u8)]` enums of three variants.
  `cf7f0a0` 5.54 / 5.64 s (least / median `cargo +nightly check`) and 25,848,090 bytes of expansion; `0720b2a` 3.40 /
  3.48 s and 14,595,190 bytes: 39% of the check and 44% of the expansion less. No flag restores the cut, so the
  difference also holds the commit's other changes; for this shape they are small (`bench.py --expand --shape bitflag`,
  one declaration, `-Zunpretty=expanded`): `From`/`TryFrom` for 12 primitives in place of `Into`/`TryInto` (the two to
  `f32` and `f64` are the cut), `u32` shift amounts in place of `usize` (6 impls), one added
  `PartialEq<Enum> for Value`, and three `make` bodies fewer (provided `Make` methods). The rest is the cut: one
  declaration falls from 130,592 to 74,674 bytes, from 367 to 218 functions, and from 141 to 110 `impl`s; the removed
  functions are `+ - * / %`, their assignments and `checked_*` forms with their `{Op}Rhs` slots, `into_f32` and
  `into_f64`, every `core_*` row but `core_bits` (`from_be_bytes`, `midpoint`, `pow`, `overflowing_*`, …), and the
  aliases. The current tree checks in 4.93 / 5.03 s with 14,363,790 bytes (its slower macro: ADR 0022).

## Rejected alternatives

- **A `bitflags`-style struct with associated consts.** A `bitflags!` reference expansion (`my_thingy`, added in
  `ef7c6e9`, removed in `455cb27`) was compared; the enum plus `{Enum}Value` design was chosen. No reason recorded.
- **Optional repr with an `isize` fallback.** The user: "Do not use isize as fallback. Require either
  `bitflag(repr = <N>)` or `#[repr(...)]`."
- **`#[repr(T)]` on the enum as an alternative to `repr = T`.** Implemented first (`7f826e8`, with both forms an error
  "even if their value matches") and removed in `42b03b9` ("config surface"); no further reason was recorded.
- **`suffix = ".."` beside `value_name`.** Removed in `42b03b9` ("config surface") for `value_name = Ident` alone; no
  further reason was recorded.
- **Root `Make`/`Math`/`Cmp`/`unsafe` friends.** They "only implemented private marker traits that nothing bounds on"
  (`10abfea`); a test even pinned that root `unsafe` granted nothing. Before `404be48` an unknown root capability
  (`-> Inspector`) and `without = friend` were accepted and then failed in rustc.
- **Deciding protocol traits by their emitted name** (`is_blind_trust_capability`). It misread a generic parameter that
  renamed the trait and a `friends` capability whose name happened to match. The protocol carries the capability
  (`ProtocolCapability`) instead.
- **Skipping the nested `resolve()` when `integral = [..]` is absent.** Two paths for one meaning; `expandem` showed the
  only difference was `Neg`/`_neg` for a signed repr (13 lines).
- **Integral `Not` and `Neg` on the value.** `!flags` must stay within the declared flags, and negation means nothing
  for a set. Signed values carried `Neg` until 2026-11-29.
- **A `repr` flag for the value type's `#[repr(transparent)]`.** Single generated items are not configurable (ADR 0022);
  the layout of a wrapper is part of its contract.
- **Decimal unknown bits.** An early sketch; switched to `bitflags`-compatible hex rather than inventing another text
  format.
- **The flags `clone`, `copy`, and `impl_value`.** Turning one off reached rustc unless the item supplied the impls
  itself: the generated functions copy flags, and the enum's functions call the value type's integral impls. Removed
  2026-12-12; they are unknown flags.
- **Masks through a validated `all()`, and `from_bits`/`from_bits_truncate` validating the retained input first.** Under
  a nested domain that excludes the variants' union (`domain = {0, 1, 2, 4}` beside `A = 1, B = 2, C = 4`) every mask
  panicked, and `from_bits_truncate(0xff)` panicked on the bits it was asked to drop.
- **Naming a flag only while all of it is still unnamed.** A flag overlapping a named one (`A = 1, C = 5`) printed as
  `A | 0x4`, and a zero flag was named in every value; `bitflags` names both as above.
- **Arithmetic and float conversions on the value.** `+`, `-`, `*`, `/`, `%`, their assignments, and `into_f64` and the
  like computed with the bits as a number; removed 2026-12-12.
- **Aliases of the set methods** (`all_named`, `all_known`, `with`, `without`, `unset`, `contains_any`,
  `truncated_into_known_bits`, `truncate_into_known_bits`). Several names for one operation; removed 2026-12-12 for one
  name each.
- **The enum's bit operators through the value type's set methods.** `P::A | P::B` built the left variant's value, the
  right-hand side's through `from_bits_retain`, and the set method's result, each validated: an out-of-line `valid`
  callback ran three times. Replaced 2026-12-13 by one validation of the combined bits (Evidence).

## Consequences

- Value-level capabilities live only under `integral = [friend = ..]`.
- Text compatibility with `bitflags` is grammar only; the type model stays typekin's.
- A signed `repr` gives no `Neg` on the value type; code that negated flag values uses `!`.
- Code that added, multiplied, or converted flag values to floats goes through `bits()`; code that used a removed alias
  calls the remaining name (`with` → `union` or `inserted`, `without` → `difference` or `removed`, `unset` → `remove`,
  `contains_any` → `intersects`, `all_named`/`all_known` → `all`, `truncate_into_known_bits` → `truncate`,
  `truncated_into_known_bits` → `truncated`).
- The enum's `&`, `|`, and `^` no longer panic on a `Bit` friend whose bits the nested validation rejects alone when the
  result passes; a rejected result panics with the same message as before.
