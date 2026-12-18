# ADR 0026: `Within` friends and the domains types publish for proofs

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-14: `Published` and `Vouched`, unvouched sources validated; 2026-12-15:
  the items on the carrier behind `__TYPEKIN`, `Voucher` instead of the traits; 2026-12-17: domains through `IntKin`,
  `FloatKin`, and `TextKin` in the crate `typekin-proof`, the engines compiled once, float sources, every mode, a
  crate-root `forbid(unsafe_code)` invisible to the macro)
- Related: `typekin-proof/src/lib.rs` (`IntKin`, `FloatKin`, `TextKin`), `typekin-proof/src/int.rs` (`IntDomain`,
  `Form`), `typekin-proof/src/float.rs` (`FloatDomain`, `FloatForm`), `typekin-proof/src/text.rs` (`TextDomain`),
  `typekin-proof/src/within.rs`, `typekin-proof/src/rescale.rs`, `typekin-proof/src/implied.rs` (the engines),
  `typekin-macros/src/integral/within.rs` (`plan_within`, `make_within_check`, `within_proof_call`, `make_within`),
  `typekin-macros/src/zmachinery/zz_carrier.rs` (the carrier; the handle of the C1 fallback),
  `typekin-macros/src/domain/within.rs` (`Opaque`, `ResolvedDomain::values`, `MAX_MODULUS`, `MAX_EVALUATIONS`,
  `MAX_PIECES`), `typekin-macros/src/domain/float.rs` (`ResolvedFloatDomain`),
  `typekin-macros/src/zmachinery/zz_friend.rs` (`Capability::Within`, `check_within`), `xscript/shared_bench/bench.py`,
  `typekin-macros/examples/my_within.rs`; ADR 0001, ADR 0004, ADR 0005, ADR 0006, ADR 0007, ADR 0008, ADR 0010, ADR
  0011, ADR 0012, ADR 0013, ADR 0014, ADR 0018, ADR 0023, ADR 0024, ADR 0025, ADR 0027, ADR 0028, ADR 0029, ADR 0032,
  ADR 0034, ADR 0038, ADR 0040, ADR 0041

## Context

Converting wrapper `S` into wrapper `T` when every value of `S` is valid in `T` otherwise needs either validation whose
error path cannot be taken (`T::try_make(s.raw()).expect(..)`) or a construction that skips validation on the author's
word. `Within` proves the subset at compile time, so the conversion has no branch and no panic path.

A proc macro sees only its own item: the target cannot read the source's domain at expansion. So every type publishes
what it can hold, reached through the type that another type's generated code names, in constants rustc evaluates, from
any crate. The same data serves every proof over another type's values: `Within`, `typekin` friends (ADR 0025),
`Rescale` (ADR 0027), and packed fields (ADR 0029).

Three constraints shape where that data lives. A type path is all one expansion knows of another type, and only the type
system resolves it: a renamed import, an alias, or a re-export leads to the type, not to its hidden module (ADR 0013).
Every item added to the type's inherent namespace can collide with the user's own (E0592, ADR 0001). And crates in one
graph may be expanded by different typekin versions, so the published format is an interface between versions.

## Decision

The 2026-12-17 revision replaces the carrier's published methods, the `__TYPEKIN` handle (except for the C1 fallback,
below), and `Voucher` with one typed domain per type, published through a trait of the crate `typekin-proof`.

### The capability

``` rust
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=255, friend = [_(Percent) -> Within, _(u8) -> Within])]
pub struct Byte(u16);

let byte = Byte::of(Percent::try_make(42).unwrap()); // a plain cast
```

- `Within` is a friend capability: `friend = _(Source) -> Within`, also in lists and beside `Rel`, `Math`, and `Bit`. It
  implies `Make` and changes only how `Make` constructs; it grants nothing else and has no capability trait of its own
  (its protocol trait under the `checked` overlay, which keeps `of`, is ADR 0008's and ADR 0024's).
- **Conversion.** `T::of(s)` converts through the source's raw value: a wrapper's `raw()` (ADR 0018), a primitive's own
  value, cast `as` the target's raw type. The cast is lossless because the proof includes the target's raw range (for a
  float target, the bits move unchanged within one primitive kind, F1, or every source value is exact in the target,
  F2). An explicit conversion beside `Within` is an error
  (`` `Within` converts through the source's raw value; write `_(Percent)` ``). A friend that is no typekin type proves
  itself through one it converts into, `_(Foo) via Bar -> Within` (ADR 0025).
- **Sources and targets.** Integer targets take integer sources: integral wrappers, bitflag value types, packed records,
  and primitive integers. Float targets take float sources of the same primitive kind (F1), `f32` sources into `f64`,
  and integer sources whose every value is exact in the target (F2); an `f64` source into `f32` is a targeted error,
  since a narrowing rounds. A float source into an integer target is an error at the capability (F3). Text rejects the
  capability; the bitflag root rejects it (`` `Within` belongs in the nested `integral = [...]` friend list ``), whose
  value types take it (ADR 0028). `_(Self)` or the type's own name fails with
  `a type is always within itself; remove this friend`.
- **Beside the `typekin` marker** it is an error: `Within` is the marker plus the requirement that nothing is left to
  check (ADR 0025).
- **Construction.** The proven constructor (the carrier's `within`, ADR 0001) skips validation, writes through the same
  storage path as every constructor (ADR 0012), and keeps `debug_assert!(…, "typekin within proof violated")`. The
  friend's `make` carries the doc line "Cannot fail validation: every value of the source lies in the target's domain."
  The proof is forced in the friend's seal conversion, which `Make`, `Rel`, and `Math` share. A source the proof cannot
  trust (Trust and soundness, below) is validated there instead.
- **Every mode.** Domains, proofs, and the engines need only `typekin-proof`, at compile time; so every expansion mode
  of ADR 0041 (inline, the default, nightly) publishes a domain and is a proof source and target, and proofs work
  between types of different modes.

### The crate `typekin-proof`

- A workspace member: `#![no_std]`, edition 2024, the workspace's `rust-version`, `#![deny(unsafe_code)]` with the only
  exceptions on the `unsafe fn` declarations of the three `vouched` builders (the lint covers declarations too). It
  holds the domain types, `Form`, `FloatForm`, the text owner tag, the traits, and the engines (below), with their
  safety contracts and the versioning policy. The `nightly` feature, enabled by `facet_nightly`, selects declarations with
  const methods for C1. Feature unification changes which trait declaration is compiled, never a wrapper's mode.
- `typekin` depends on it always and re-exports it as `typekin::proof`, the three traits also in `typekin::prelude`;
  `typekin-facet` re-exports it as `proof`, so `{external_path}::proof` resolves; `typekin-macros` links the engines for its
  expansion-time decisions. `typekin-facet/src/proof.rs` and `Voucher` go.
- **Cross-version behavior.** The crate is versioned apart from typekin, slowly: it reaches 1.0 early and changes
  additively after. Cargo unifies one major, so every typekin version in a graph shares one set of domain types and
  traits, and a target expanded by one typekin version proves, type-checked, from a source expanded by another. New data
  is a new builder and accessor with a default (D4), so an older source's domain reads as "no such data". Two majors of
  `typekin-proof` in one graph make proofs between their types fail loudly (`IntKin` not implemented, or E0308), never
  silently.

### The domain types

All three are `Copy` by hand (bounds only where stored values need them), own `PhantomData<fn() -> T>` for the type they
describe, and have private fields, `const fn` builders taking and returning `self` by value, `const fn` accessors, a
safe unvouched path, and an `unsafe` `vouched(self)`.

**`IntDomain<T>`**

| Builder | Accessor | Holds |
| --- | --- | --- |
| `new(signed, bits)` | `signed()`, `bits()` | the raw type; alone it means "every raw value" |
| `with_form(Form)` / `with_no_form(&'static str)` | `form() -> Option<Form>`, `no_form()` | the values the type can hold as a form (below), or why there is none |
| `with_table(&'static [bool; 256])` | `table()` | for an 8-bit raw type, whether the type can hold each value (offset by 128 when signed); only where validation is const-callable |
| `with_extremes(min: T, max: T, text: &'static str)` | `min() -> Option<T>`, `max()`, `text()` | the former `MIN`, `MAX`, and `DOMAIN` (ADR 0023), built without validation; absent where they cannot be found |
| `with_declaration(u64)` | `declaration()` | the literal macro's guard (ADR 0034) |
| `unsafe vouched(self)` | `is_vouched()` | the type's promise (Trust, below; U8, ADR 0011) |

- **Form pieces.** A `Form` is a modulus and pieces `(residue, lo_negative, lo, hi_negative, hi)`, each holding
  `lo, lo + modulus, …, hi`, its ends in sign and magnitude (zero never negative), sorted by `(residue, lo)`.
  `Form::new` checks those invariants in a `const` panic, which is a typekin bug, never a user's. Where the form differs
  between pointer widths, the impl holds one `DOMAIN` per width under `pointer_width_cfg` (ADR 0003).
- `min()`/`max()` return `T` by value and need `T: Copy` on those accessors only, which every integer and float type is
  (ADR 0019: no flag turns it off).

**`FloatDomain<T>`**: `new(kind)` (`f32` or `f64`); `with_form(FloatForm)` / `with_no_form`; the NaN and zero flags
(`admits_nan()`, `admits_neg_zero()`, `admits_pos_zero()`); `with_extremes` (ADR 0023's float extremes: the next
representable value at an exclusive bound, infinities at open ends, `+0.0` over `-0.0`, never NaN); `with_declaration`;
`vouched`. A `FloatForm` is sorted disjoint intervals `(lo, lo_inclusive, hi, hi_inclusive)` as bit patterns of the kind
(exact, never rounded), plus the flags; built from `ResolvedFloatDomain` (ADR 0004).

**`TextDomain<T>`**: `new(owner)` (the `TextOwner` tag, ADR 0031); `with_values(&'static [&'static str])`;
`with_length(lo, hi)`; `with_chars(..)` in ADR 0032's encoding; `with_declaration`; `vouched`. A visible field publishes
no literals, every length, and every character.

**What a domain describes.** The API domain, `domain`, never `refine` (ADR 0006): it over-approximates every value the
type holds, so a dependent's proof stays sound when `refine` changes. With a visible value field the form is every raw
value (sound, proves nothing) and the table all `true`; so is a type without validation. A packed record's form is the
hull of its claimed bits, `0..=` their mask, since unclaimed bits are zero (ADR 0029). The table runs the root's
callbacks only, and is published only where they are const-callable.

### The traits

``` rust
// typekin-proof
pub trait IntKin   { const DOMAIN: IntDomain<Self>; }     // + `read` in the nightly mode (C1)
pub trait FloatKin { const DOMAIN: FloatDomain<Self>; }
pub trait TextKin  { const DOMAIN: TextDomain<Self>; }    // + `literal`, `literal_proven` in the nightly mode (C1)

// expansion of `#[typekin::integral(domain = 1..=1023)] pub struct Port(u16);`, in every mode
impl ::typekin::proof::IntKin for Port {
    const DOMAIN: ::typekin::proof::IntDomain<Self> = unsafe {
        ::typekin::proof::IntDomain::new(false, 16)
            .with_form(::typekin::proof::Form::new(1, &[(0, false, 1, false, 1023)]))
            .with_extremes(/* Port at 1 */, /* Port at 1023 */, "1..=1023")
            .with_declaration(0x356451062dba21fa)
            .vouched()                                       // U8; absent under `unsafe_code = deny`
    };
}

// a target proving from `Src`, however it was imported
const _: () = ::typekin::proof::within::int_from_int(&<Src as ::typekin::proof::IntKin>::DOMAIN, &TARGET_FORM, HEADS);

// a user
use typekin::prelude::*;
let low = Port::DOMAIN.min();
```

- **Who implements them.** `IntKin`: every integral wrapper and fixed-overlay entry point (`nominal` included, ADR
  0014), bitflag value types, and packed records through their integral core. `FloatKin`: float wrappers. `TextKin`:
  text types. Every mode; no flag withdraws them. A hand-written `impl IntKin for MyType` is allowed and documented; a
  vouched domain is then its author's `unsafe` promise. Generic friends over `S: IntKin` become possible and are not
  part of this decision.
- **Read fully qualified.** Generated code writes `<Src as ::typekin::proof::IntKin>::DOMAIN` (or `{external_path}::proof`
  under `external_path`): a trait item never clashes with the user's inherent items, needs no import, and resolves through
  renamed imports, aliases, re-exports, `Self`, and generic sources (`Src::<T>`).
- **Associated constants of traits are stable** and evaluate in constants on the `rust-version`, so data and trust need
  no nightly feature. Only per-type *functions* called in constants need const trait methods (C1, below). Under
  `konst = nightly` the impls are `const impl`s where the trait has const methods.
- **A cross-version interface with a public face.** The traits, the domain types, and their accessors are documented
  public API of `typekin-proof`; users read the extremes through them (ADR 0023). The engines are `#[doc(hidden)]`
  modules documented as typekin expansions' interface. Constants a target computes for itself (`WITHIN_PROOF_{n}`,
  `IMPLIED_{n}`) stay private items of its own carrier (ADR 0001).

### Trust

- The traits are safe; trust is the domain's `vouched` flag. `vouched` is an `unsafe fn` whose contract is "every value
  safe code can obtain as a `T` lies in this domain". Under `unsafe_code = allow` typekin writes the domain's constant
  as one `unsafe { … .vouched() }` block through `zz_lib::unsafe_block` at the type's name (U8, ADR 0011), so a
  `#![forbid(unsafe_code)]` crate is told there (a proc macro cannot see that attribute, so such a crate sets
  `unsafe_code` in its manifest's `[lints]` or per type to get `deny`, ADR 0011); under `deny` the domain is built
  without `vouched` and the type publishes unvouched data.
- `Self` in the signature binds trust to the type: `impl IntKin for Bar` can only produce an `IntDomain<Bar>` (another
  type's domain is E0308), and a vouched one needs `unsafe` in `Bar`'s own impl. A reader needs no annotation and no
  token: `<Src as IntKin>::DOMAIN.is_vouched()` folds in the proof constant.
- A source that implements no `IntKin` fails to compile at the proof (`the trait bound Src: IntKin is not satisfied`); a
  float named as an integer source likewise.

### What leaves the type and the carrier

- **The handle** `__TYPEKIN` goes, except for text types with a literal macro in the stable modes (C1, below).
- **The carrier's published items** (`within_raw`, `within_form`, `within_no_form`, `within_table`, `voucher`,
  `text_values`, `text_length`, `text_chars`, `text_owner`, the guard `lit_{hash}`) go; `within_read` and text's literal
  functions follow C1. The carrier stays for typekin's own helpers, which the type's own expansion names directly (ADR
  0001).
- **Inherent `MIN`, `MAX`, `DOMAIN`** move into the domain (ADR 0023), and the facet crate's `Bounded` goes (ADR 0038).

### Per-type functions called in constants (C1)

Text's literal check and build, and packed's read of a wrapper field, call a per-type `const fn` from another type's
expansion. A trait method is const-callable only under the unstable const traits, so:

| Item | Stable modes (default, inline) | Nightly mode (`konst = nightly`) |
| --- | --- | --- |
| Literal macro guard | `const _: () = assert!(<T as IntKin>::DOMAIN.declaration() == HASH);` (`FloatKin`, `TextKin` alike) | the same |
| Packed field read | Match the result of `<Field>::try_make(value as _)` directly; integer errors are `Copy`. | `IntKin::read(raw) -> Option<Self>` through `FieldReader` for nightly fields, inherent `try_make` for other fields |
| Text literal check and build | the handle `__TYPEKIN` and the carrier's `literal`, `literal_proven`, for text types with a literal macro only | `TextKin::literal(&str) -> Option<Self::Proof>` and `TextKin::literal_proven(Self::Proof) -> Self`, with an associated type for the private proof token |

- The nightly trait defaults its `Reader` to `Self`, so even in a mixed graph an ordinary field keeps its own const
  `try_make`. A nightly field selects `FieldReader<Self>`, which calls `IntKin::read`. The text check takes a static
  string and returns a private proof. `literal_proven` uses a const conversion only for nonallocating owners.
- **The stabilization gate.** When const trait methods stabilize and the `rust-version` reaches that release, the stable
  modes take the nightly mode's methods, the handle and its fallback go, and the `rust-version` rises with it. Until
  then the remaining text handle is documented as the one hidden associated item typekin adds to a type (ADR 0013).

### Forms

- `ResolvedDomain::values(width) -> Result<Form, Opaque>` is the exact value set of a resolved integer domain per
  pointer width, over the typed `Width` and `IntTy` bounds closure proofs share (ADR 0005). Each leaf contributes its
  breakpoints and the period its truth repeats with; between consecutive breakpoints the domain is constant on each
  residue class of the lcm of the periods, and one exact evaluation per segment and class decides it. The written proofs
  are ADR 0005, E9–E11.
- Forms must be exact: a source's holds every value it can hold, a target's only valid ones. An exact evaluator
  (`ResolvedDomain::contains`, returning `bool`) handles every lens, value, and width, and is the oracle the
  differential tests compare forms against.
- **Caps.** `MAX_MODULUS = 1024` (the target-side check walks one progression per residue), `MAX_EVALUATIONS = 65_536`
  (segments times modulus; bounds expansion time), `MAX_PIECES = 256` (bounds the published constant; sampling stops
  once the merged pieces pass it). Beyond them the domain is `Opaque` with a reason, and so are `valid` callbacks
  (paths, not bodies), the `count_ones`/`count_zeros` lenses (their results follow no interval or period), and `isqrt`
  with `mul`. The reasons follow ADR 0007's wording:
  `the domain of Wide has more than 256 pieces, the subdomain proof limit`.
- A float's form is its `ResolvedFloatDomain` as bit-pattern intervals and flags; lenses and `mul` without an exact form
  are opaque, with a reason.

### The proof

- **Engines compiled once.** The subset check (`within_subset`, sign-magnitude values, a walk budget of
  `WITHIN_BUDGET = 65_536` steps, far below rustc's `long_running_const_eval`), the table walk, refutation and
  explanation message builders, the closure-enumeration engine (ADR 0005 E28), `gcd`, and the rescale hull and map (ADR
  0027) are `const fn`s of `typekin-proof` (`within`, `rescale`, `implied`). Generated code calls them in every mode; no
  engine text is emitted into any expansion, and `facet::within` and `facet::rescale` go (ADR 0038). `typekin-macros`
  calls the same functions for primitive sources, closure proofs, and its unit sweeps: one compiled source.
  Messages stay byte-identical (ADR 0007). Entry points over domains: `within::int_from_int`, `float_from_float`
  (same primitive kind and `f32 → f64`), `float_from_int`; `rescale::…` (ADR 0027, integers only); `implied::…`
  (the `typekin` friends' conjunct checks, ADR 0025); packed window checks (ADR 0029).
- **Primitive sources** are decided at expansion (the macro sees both sides): the source's whole range per width against
  the target's form. A refutation is an error at the friend with the least counterexample. Where the target has no form
  (callbacks) and the source is 8-bit, rustc decides instead by running the target's validation on all 256 values, if
  that validation is const-callable; otherwise the friend fails with `cannot prove …` and the reason.
- **Typekin sources** are proven in a private associated constant of the target's carrier, `WITHIN_PROOF_{n}`, that
  rustc evaluates, reading `<Src as IntKin>::DOMAIN`:
  - the **table tier** when the source's domain has a table and the target's validation is const-callable: every value
    the table admits must fit the target's raw range and pass the target's own validation (`is_valid`, ADR 0001),
    callbacks included. The table is used even where a form exists: it is exact by construction, independent of the
    analyzer;
  - otherwise the **form tier**: the source's form against the target's form at the compiled width; a missing form on
    either side fails with its reason.
  - Both tiers are written once per target, in the carrier's private `within_check`, which takes the source's domain and
    the messages' heads and calls the engine. A generic target's free proof (below) keeps the tiers inline, since it
    names neither `Self` nor the target's parameters.
- **Target side.** The target's form is its accepted validation (`refine` included, ADR 0006), so a target with
  callbacks proves only through the table tier. Under `konst = read` a target's callbacks are not const-callable, so a
  target with callbacks cannot prove a wrapper source (ADR 0010).
- **Forcing.** Non-generic targets force each proof during `cargo check` (`const _: () = TItems::WITHIN_PROOF_0;`). A
  generic target's proof that names none of its parameters (nor `Self`), neither in the source nor, for the table tier,
  in the target's validation, is a free `const _: () = …;` holding the proof itself, so `cargo check` reports it too;
  any other generic proof is forced in the friend's conversion, so `cargo build` reports it where the conversion is
  instantiated.
- **Failures** follow ADR 0007's format (`Byte not within Positive: value not in 1..: 0`); a missing form appends its
  `no_form()` reason after `cannot prove Wide within Narrow:`.

### Float sources (F1, F2, F3, F5)

Typekin stores a float and validates the stored value; it computes a float from another value only where the conversion
is exact.

- **F1, float → float `Within`, same primitive kind** (`f32` into `f32`, `f64` into `f64`; the bits move, no
  conversion). The source's `FloatForm` is a subset of the target's accepted form: every interval contained (exact
  bit-pattern ends), NaN admitted only where the target admits it, each zero only where admitted.
- **F2, exact widenings.** `f32 → f64`: every `f32` (±0, ±inf, and NaN included) is exactly an `f64`; the source's
  `FloatForm` is widened exactly and checked as in F1. Integer → float where every value the source can hold is exactly
  representable: |v| ≤ 2^24 (`f32`) or 2^53 (`f64`), or larger values provably multiples of a sufficient power of two
  from the integer form's residues. Decided at expansion for primitives (`u8`/`i8`/`u16`/`i16` into `f32`, up to
  `u32`/`i32` into `f64`), from the published `IntDomain` form for wrappers (`within::float_from_int`). A refutation
  names the first inexact value; the exact values are then checked against the target's form as in F1.
- **F3, float → integer `Within`**: rejected, with a targeted error at the capability. A float value is no integer
  value.
- `f64 → f32` `Within` is a targeted error at the capability (a narrowing rounds); float `Rescale` stays rejected (ADR
  0027, a linear map rounds).
- **F5, `typekin` friends with floats** from the sources F1 and F2 accept skip implied conjuncts by `FloatDomain`
  subset, their engines (ADR 0025); an `f64 → f32` friend is a targeted error. Packed float fields stay out of scope.
- Floats keep rejecting `Bit` and integer-only flags.

### Trust and soundness

- A vouched source's published values are trusted. A source value built outside its domain by user `unsafe` code is not
  checked again in release builds.
- An unvouched source (`unsafe_code = deny`, or a hand-written impl that does not vouch) is never trusted: the seal
  conversion validates its raw value against the target, panicking with the target's ingress message
  (`Present: value not in 1..=100`); rustc folds the check away for vouched sources. Under `checked`, which may not
  panic (ADR 0008), the proof constant rejects the source at compile time instead:
  `Level not within Whole: published domain not vouched for`. Primitive sources are unaffected.
- A wrong proof, or such a value, stores an invalid value in release builds. Under the default `unsafe_code = allow`
  that is undefined behavior through the storage and read assumptions (U1, U2, U6; ADR 0011); under `deny` it is an
  invalid but defined value, or a panic at an enum- or `NonZero`-storage write, whose test runs in every build. A source
  value outside its own enum storage's hull is undefined behavior at every level that has enum storage. Debug builds
  panic first at the proven constructor's `debug_assert!`.

### Source-side `Within` is not provided

A target declares its `Within` friends, so it must name the source. A target in an upstream crate cannot name a source
in a downstream crate, so the downstream validates:

``` rust
// upstream crate
#[typekin::limit(domain = 1..=65_536)]
pub struct QueueCapacity(usize);

// downstream crate
#[typekin::limit(domain = 1..=1024)]
pub struct ServerCapacity(usize);

let capacity = QueueCapacity::try_make(server.raw()).expect("1..=1024 ⊂ 1..=65_536");
```

It writes `try_make` (with `error = Name` for a typed error), or the upstream names a type the downstream converts
through, `_(Foo) via Bar -> Within` (ADR 0025). The reasons against a source-side declaration are under "Rejected
alternatives".

## Evidence

- **8-bit tables only.** Exhaustive const evaluation of 2\^16 values checks in 0.22 s, while 2\^20 values trip the
  deny-by-default `long_running_const_eval` lint after 2.35 s (development machine, rustc's evaluation of the table
  walk).

- **Zero cost.** The assembly case `typekin-macros/src/ztests/e2e/asm_case_within.rs` compares a proven `of` with the
  bare cast at opt-levels 1, 2, 3, `s`, and `z` (`NonZero` storage on both sides and a signed primitive source
  included); its control pairs the same casts with validating friends, which must still differ (ADR 0040). Float
  `Within` (same primitive kind) gets the same cases when implemented.

- **One check per target.** Each further `Within` friend repeated the target's form literals per width and the table
  walk: 10 targets on `u32` with a 31-conjunct domain (`0..=1_000_000 & !{a} & …`) and 10 `Within` friends each,
  `xscript/shared_bench/bench.py --shape within --runs 5` (method as in ADR 0001's Evidence: rustc 1.102.0-nightly
  cb1dc3302 2026-12-11, x86_64-unknown-linux-gnu, consumer `cargo check` in the dev profile, least and median of 5
  alternated runs, `#[typekin::integral]` expansion of the whole crate from `-Zmacro-stats`):

  +------------------------------------------------+--------------+--------------+------------+-------------+
  | tree                                           | `check` best | `check` med. | exp. lines | exp. bytes  |
  +================================================+=============:+=============:+===========:+============:+
  | base `3a7f03d`                                 | 0.67 s       | 0.69 s       | 65,020     | 3,568,980   |
  +------------------------------------------------+--------------+--------------+------------+-------------+
  | `__is_valid` at every check (`a6033e9`)        | 0.63 s       | 0.65 s       | 63,940     | 3,418,180   |
  +------------------------------------------------+--------------+--------------+------------+-------------+
  | and `__within_check` (`0ed1fc3`)               | 0.55 s       | 0.57 s       | 55,440     | 2,623,330   |
  +------------------------------------------------+--------------+--------------+------------+-------------+

  The final tree (`4622236`, ADR 0001's threshold), in a second run against base: 0.57 s against 0.69 s (medians 0.57
  and 0.70), 2,622,750 against 3,568,980 bytes.

- **The handle and the token** (the 2026-12-15 design, kept for the C1 fallback). On 2026-12-15, in scratch crates on
  rustc 1.97 (the `rust-version`) and the nightly above: `Renamed::__TYPEKIN.within_table()` through a renamed import,
  `Gen::<T>::__TYPEKIN.within_read(…)` in a generic `const fn`, and an array length from a handle method all evaluated
  in constants; a caller's inherent `WITHIN_TABLE` and `within_read` on the type compiled beside the carrier's. Across
  three crates, a genuine type's `Voucher` proved a source in a `#![forbid(unsafe_code)]` target; a look-alike minting
  its own failed there (`usage of an unsafe block`), and one returning a genuine type's `Voucher<Foo>` for itself failed
  with E0308.

- **The 2026-12-17 design.** The builders compile on the `rust-version`. `fx_compile_fail.rs` covers a vouched domain
  minted under `forbid(unsafe_code)`, a domain of another owner, and a float named as an integer source.
  `xscript/compat/mixed.sh` exercises proofs across modes and across two facade versions using one proof crate.

## Rejected alternatives

- **Reading the source's domain in the macro, or copying it into the target's configuration.** A proc macro cannot see
  other items; a copy of the source domain in the target's configuration would drift.

- **An `unsafe` friend plus documentation.** The status quo `Within` replaces; the `unsafe` capability itself is gone
  with blind trust (ADR 0025). "`Within` proves what `unsafe` trusts."

- **A runtime check with a `#[cold]` panic.** Still a branch and a panic path; the assembly comparison would keep
  differing from the bare cast.

- **Exhaustive tables for 16-bit and wider sources.** 2\^20 already trips `long_running_const_eval`; 2\^16 is cheap but
  excluded to keep compile cost flat (see Evidence).

- **A form proof where a table is available.** The table is exact by construction, independent of the analyzer.

- **Lenses modeled only at zero** (the first `lens_value`). Replaced by the exact evaluator, which is the oracle for
  forms and tests.

- **Unbounded forms.** The caps bound the target's loop, expansion time, and constant size, and stay well below the
  `long_running_const_eval` threshold.

- **Proving through `valid` callbacks, `count_ones`/`count_zeros`, `isqrt` with `mul`.** These stay opaque: callbacks
  are paths, not bodies. The only way through is the 8-bit table when the callback is const-callable.

- **Two subset checks** (one in the proc macro over `Int`, one in emitted tokens, pinned by differential tests). The
  original design; the single `const fn` that typekin both compiles and emits replaced it, and now compiles once in
  `typekin-proof`.

- **Engines emitted verbatim into each target, and a rendered copy in `facet::within`/`facet::rescale`.** The design until
  2026-12-17 (ADR 0038's proof engines): `domain/within_const.rs` and `integral/rescale_const.rs` were compiled into
  `typekin-macros` and emitted as text, items private, into every target's `const _` scope, and a `with = external` target
  imported the rendered copy. Every target paid the text's expansion and compile cost again, and the engines' locals
  kept `__` to survive caller globs. A compile-time crate holds them once.

- **Superseded: a required runtime helper crate for the proof.** "Every helper the const proof needs is emitted at the
  target site; the facet crate is never a required dependency, and under `with = external` it holds the same file (ADR 0038)."
  Superseded on 2026-12-17: `typekin-proof` is a required crate, but a compile-time one, holding nothing in the binary,
  and not the facet crate (ADR 0041).

- **The proof module inside `typekin-facet`** (`typekin-facet/src/proof.rs`, re-exported as `typekin::proof`, the design until
  2026-12-17). It tied a type that must stay one across typekin versions to the fast-moving facet: two facet majors
  in a graph make every cross-version proof E0308, and the inline mode could not prove.

- **Shared facet traits for proofs** (excluded 2026-12-15). The proof traits live in `typekin-proof`, a compile-time
  crate, not among the facet crate's traits.

- **A construction path of its own for proven values** (`new_unchecked` written into `_within`). `_within` uses the
  storage path every constructor uses, so `unsafe_code` alone decides whether `unsafe` appears, and under
  `unsafe_code = deny` a proof bug cannot become undefined behavior.

- **No check on proven paths.** The `debug_assert!` stays as a safety net for analyzer bugs, free in release.

- **A new configuration key.** As a capability it reuses friend parsing, `of`, and `Make` routing. The name `Within`
  reads as "source is within target" and avoids `core::ops::Sub`.

- **A generated `From`.** Friendship is not `From` (`PHILOSOPHY.md`); users write a one-line `From` that calls `of`.

- **A generated narrowing `TryFrom` the other way.** Expected rejection belongs to user-written `TryFrom`.

- **A user conversion function.** `Within` converts through the source's raw value (ADR 0025 owns this rejection).

- **Superseded: floats, and `point` over a float.** "Float rounding and NaN need a separate design." Superseded on
  2026-12-17 by F1, F2, and F5 (float domains as exact bit-pattern intervals with NaN and zero flags; exact widenings);
  F3, float → integer `Within`, stays rejected.

- **Inexact float calculations in proofs (narrowings, float → integer, float `Rescale`).** `f64 → f32` and float →
  integer `Within`, and `Rescale` with float sources or targets, as considered on 2026-12-17. Correct float arithmetic
  for every use case at once is too hard to get right; typekin computes a float only where the conversion is exact (F2),
  and validates the stored value otherwise.

- **A capability trait for `Within`.** It only alters `Make` routing.

- **A flag withdrawing the items (`without = within_source`), turned off by `nominal`.** Published items are API the
  author may not want: dependents compile against the domain they describe, and their names are taken on the type. But a
  colliding user item is cheaper to rename, the flag was the only reason `nominal` needed a special case, and a
  `nominal` value's raw value is readable through `raw()` anyway. With the trait, nothing is taken on the type.

- **Hidden, versioned names** (`__TYPEKIN_WITHIN_V1_*`, `__typekin_within_v1_read`, `__TYPEKIN_TEXT_V1_*`,
  `#[doc(hidden)]`). Implemented first and removed (`669e0b1`): they had to be `pub` for other crates, so they were
  public API pretending to be internal. The hidden raw accessor beside them is ADR 0018's.

- **Public, documented inherent items on the type** (`WITHIN_RAW`, `WITHIN_FORM`, `WITHIN_NO_FORM`, `WITHIN_TABLE`,
  `within_read`; text's `TEXT_VALUES`, `TEXT_LENGTH`, `TEXT_CHARS`, `TEXT_OWNER`). The design until 2026-12-15. They
  took names in the type's inherent namespace, which is crate-wide: a caller's own `impl Port { fn within_read(..) }`
  anywhere in the crate collided (E0592), every bitflag variant of one of their names had to be rejected, the type's
  documentation carried a proof interface its users never call, and their tuple formats were frozen public API.

- **`Published`, `Vouched`, `Trust`, `VouchedBy`, `Unvouched`, and `vouched::<S>()` in `typekin::proof`.** The design of
  2026-12-14 until 2026-12-15: every integer and text type implemented `Published { type Trust; }` and, under
  `unsafe_code = allow`, `unsafe impl Vouched`. Replaced by `Voucher` (below), then by trust inside the domain: the
  bound `S: Published` in every proof and two trait impls per type bought nothing a flag set by an `unsafe` builder and
  bound by the trait signature does not.

- **Carrier methods behind a `__TYPEKIN` handle, trust as `Voucher<T>`.** The design of 2026-12-15 until 2026-12-17: a
  `#[doc(hidden)] pub const __TYPEKIN: {Type}Items` on every type, the published data as `const fn` methods of the
  carrier (`within_raw`, `within_form`, `within_no_form`, `within_table`, `within_read`, `voucher`, `text_*`), trust as
  a token `Voucher<T>` with an `unsafe` constructor. It still put one item on every type (a caller item of that name
  collided), its data was untyped per-method tuples, and trust needed the reader to annotate
  `let voucher: Option<Voucher<Src>> = …` to bind the token to the source. Kept only for the C1 fallback.

- **The handle typed as the domain** (`const __TYPEKIN: Domain<Port>`). Typed and trust-bound, but still an inherent
  item on every type, and the per-type callables (C1) have no place in a shared type.

- **The domain through the handle** (`Port::__TYPEKIN.domain()`), the first version of the 2026-12-17 design. Still an
  item on the type; the trait binds trust by its signature and admits generic sources.

- **A trait from the handle to the carrier** (`<Port as typekin::proof::Published>::Items`, the carrier's items read
  through the projection). It works (verified: a projection reaches the carrier's inherent `const fn`s on stable, and a
  caller's inherent impl through the projection is E0118), but it is a shared trait in every expansion; the user ruled
  shared traits out then. Superseded by the `Kin` traits, which carry the data itself, not a way to the carrier.

- **An inherent associated type on the type** (`Port::Items`). Unstable (`inherent_associated_types`).

- **Finding a type's module from its path.** Free items in the hidden module for each published value
  (`__port::WITHIN_TABLE`), a `__bar` module beside `Bar`, a published `pub mod __foo`, or a `{Type}Proof` module
  holding the items, its name configurable. A consumer only sees the source as written and a proc macro cannot resolve
  names: a renamed import (`use x::Port as Renamed`), an alias, a re-export in another module or crate, or `Self` leads
  to the type but not to the module, so every consumer would import `PortProof` beside `Port` or name the source by its
  path. A proc macro cannot place a module at the crate root (only `#[macro_export]` macros go there), and a consumer
  could not name another crate's root anyway. A trait is reached through the type itself, with no import.

- **Superseded: a trait linking the type to its proof items** (`<Port as Published>::Proof`). "The trait would have to
  live in a crate every consumer depends on; the facet crate is never a required dependency, and a new required crate would
  be one in all but name." Superseded on 2026-12-17: `typekin-proof` is that required crate, a compile-time one
  versioned for stability across typekin versions (ADR 0041).

- **Const generics on the user's type** (`Port<const D: Domain = …>`; needs `adt_const_params`, and forms need
  `unsized_const_params`). Even stabilized, a parameter cannot name its owner, so trust cannot be bound to the type;
  every type shows the parameter; defaults do not apply in expression position; aliases cannot take it.

- **A shared generic wrapper struct** (`typekin::Wrapper<Tag, P, const D>` with aliases per type). Users could not write
  inherent impls or most trait impls on their own types (E0116, E0117).

- **Only existing public API as evidence** (`MIN`, `MAX`, a const `try_make` enumeration). No holes on wide types, not
  const under `konst = read` or `none`, and no trust.

- **An `unsafe trait` as the promise** (`unsafe impl IntKin`). Two `unsafe` sites per type (the impl and the data), and
  no way for an `unsafe_code = deny` type to publish unvouched data; the `unsafe` builder keeps one site and the
  unvouched path.

- **Source-side `Within`** (`#[typekin::limit(domain = 1..=1024, within = [upstream::QueueCapacity])]` emitting
  `impl From<ServerCapacity> for QueueCapacity` through the target's `_within`, without validation). Target-side
  `Within` proves inside the target's crate, with the target's own validation, and constructs through its private
  `_within`; the source-side form inverts that: a downstream crate proves a claim about an upstream type it cannot see
  and then builds that type without validation.

  - *The target publishes the wrong set.* A proof needs an over-approximation of the source and an exact target. Every
    wrapper publishes only the former, deliberately loose:

    +---------------+------------------+------------------------------------------------------------------------------+
    | Target has    | It publishes     | Read as the target's accepted set                                            |
    +===============+==================+==============================================================================+
    | `refine`      | the API domain   | a source within `domain` but outside `refine` is stored unvalidated:         |
    |               | `domain`         | undefined behavior under `unsafe_code = allow` (U1, U2, U5, U6)              |
    +---------------+------------------+------------------------------------------------------------------------------+
    | `valid`       | no form, a       | provable only by calling the target's validation, which the table tier does  |
    | callbacks     | reason           | for 8-bit sources alone                                                      |
    +---------------+------------------+------------------------------------------------------------------------------+
    | a visible     | every raw value  | sound, proves nothing                                                        |
    | field         |                  |                                                                              |
    +---------------+------------------+------------------------------------------------------------------------------+

    A second published description per wrapper, its exact accepted domain, would make `refine` visible to downstream
    crates, and narrowing it would break their builds, which ADR 0006 prevents.

  - *It needs a public constructor that skips validation.* `_within` is private. A safe exported one lets any crate
    build invalid values without `unsafe`: undefined behavior under `unsafe_code = allow` (enum and pattern storage,
    U1's assumptions, `new_unchecked`). An `unsafe fn` (or an `unsafe` trait carrying the proof) is sound, but the
    target's invariant then rests on generated code in other crates, possibly expanded by another typekin version, and
    the target's author cannot audit who builds its values. The only constructor another expansion calls validates.

  - *The published data becomes a wider cross-version interface.* Crates in one graph may use different typekin versions
    (semver-incompatible ones coexist). The source-side form adds the accepted domain and the unchecked constructor to
    the interface that already crosses crates, so every later change of meaning needs a parallel one.

  - *Its diagnostics cannot be targeted.* Expanding the source sees only a path. Whether it names a typekin wrapper, an
    alias of a primitive, a float wrapper, or a type with `refine` or callbacks is unknown at expansion, so the targeted
    diagnostics it would need become rustc's name-resolution errors or constant-evaluation failures; only a literal
    primitive name can be rejected at expansion.

  - *The upstream domain silently becomes a compatibility promise.* Narrowing `domain`, or adding `refine` (were it
    published) or a callback, breaks downstream builds, each a breaking upstream release the upstream author cannot see
    coming, since nothing upstream records the dependents.

  - *It inverts ownership of friendship.* The target decides its friends and their capabilities (ADR 0024;
    `PHILOSOPHY.md`, "Friendship Is an Infallible Contract"); the source-side form lets any downstream crate create an
    infallible, validation-skipping conversion into the target without its consent.

  - *The partial variant multiplies the interface.* A `typekin`-style source side (validate only what is not implied)
    needs the target's per-conjunct implication items (`IMPLIED_{n}`, computed inside the target for its named friends)
    as a third cross-crate interface, and its panic path would have to follow whether the target is `checked`.

  - *The gain is small.* The cost avoided is one validation per conversion, which the caller writes as `try_make` and
    which LLVM can fold where the source's storage tells it the range (ADR 0012; not measured for this case). The
    `expect` is ugly, not unsound.

  Variants: the proposal as written (no opt-in, a safe hidden constructor) is unsound under `unsafe_code = allow`
  through any downstream caller, and for targets with `refine`; trusting the published API domain as the target is
  unsound for `refine` targets; rejecting only `refine` targets while keeping a safe constructor is still unsound. A
  narrow, sound variant (a target-side opt-in such as `with = within_target` publishing the exact accepted domain and an
  `unsafe fn` constructor, `refine` or callback targets rejected at constant evaluation, no partial variant) is as cheap
  per conversion as target-side `Within` but still adds a cross-version unsafe interface, non-targeted diagnostics, and
  an upstream compatibility promise for a saving of one folded check; it is the design to start from if the need
  returns.

## Consequences

- 16-bit and wider sources with callbacks or very irregular domains cannot be proven (`Opaque`); users fall back to
  `try_of`, a `typekin` friend (which skips what it can, ADR 0025), or validation.
- Every integer, float, and text type, `nominal` included and in every mode, publishes exactly one domain through its
  kind's trait and costs the type no associated item, except the handle of a text type with a literal macro in the
  stable modes until const trait methods stabilize.
- Every expansion depends on `typekin-proof` (compile time only). Its domain types, traits, and accessors are public API
  with a slow, additive versioning policy; the engines are hidden interface, versioned with it.
- No wrapper publishes an accepted-domain form or an unchecked constructor; dependents see `domain`, and narrowing
  `refine` never breaks them.
- A wrong form or subset check can break the domain invariant (undefined behavior under `unsafe_code = allow`): keep the
  forms, the tables, and `contains` agreeing and the differential tests exhaustive; float forms get exhaustive `f32`
  sweeps where feasible, sampled `f64`, and a reference evaluator.
- Tests: `typekin-macros/src/ztests/e2e/test_within.rs` (with `fx_within.rs`; construction, refutations, `via`,
  `typekin` friends), `typekin-macros/src/ztests/e2e/test_within_asm.rs`, compile-fail cases for refuted, unprovable,
  other-crate, pointer-width, and generic targets and for `of` under `checked`,
  `typekin-macros/src/ztests/unit/t_domain_within.rs` (forms against `contains`), and
  `typekin-macros/src/ztests/unit/t_integral_within.rs` (diagnostics and tokens); the 2026-12-17 design adds domain
  contents per kind, `is_vouched()` under `allow` and `deny`, the forgery shapes, proofs across modes, and float proofs.
