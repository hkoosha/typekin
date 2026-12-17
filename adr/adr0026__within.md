# ADR 0026: `Within` friends and the items sources publish for proofs

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-14: `Published` and `Vouched`, unvouched sources validated; 2026-12-15:
  the items on the carrier behind `__TYPEKIN`, `Voucher` instead of the traits)
- Related: `typekin-macros/src/integral/within.rs` (`make_within_source`, `within_read_fn`, `source_form`,
  `within_table`, `plan_within`, `make_within_check`, `within_proof_call`, `within_proof_body`, `make_within`),
  `typekin-macros/src/zmachinery/zz_carrier.rs` (the carrier and its handle), `typekin-rt/src/proof.rs` (`Voucher`),
  `xscript/shared_bench/bench.py`, `typekin-macros/src/domain/within.rs` (`Form`, `Opaque`, `ResolvedDomain::values`,
  `MAX_MODULUS`, `MAX_EVALUATIONS`, `MAX_PIECES`), `typekin-macros/src/domain/within_const.rs` (`within_subset`,
  `WITHIN_BUDGET`), `typekin-macros/src/integral/flags.rs` (`IntegralName::WithinRaw`, `WithinForm`, `WithinNoForm`,
  `WithinTable`, `WithinReadFn`), `typekin-macros/src/zmachinery/zz_friend.rs` (`Capability::Within`, `check_within`),
  `typekin-macros/examples/my_within.rs`; ADR 0001, ADR 0005, ADR 0006, ADR 0007, ADR 0008, ADR 0010, ADR 0011, ADR
  0012, ADR 0013, ADR 0014, ADR 0018, ADR 0024, ADR 0025, ADR 0027, ADR 0028, ADR 0029, ADR 0038, ADR 0040

## Context

Converting wrapper `S` into wrapper `T` when every value of `S` is valid in `T` otherwise needs either validation whose
error path cannot be taken (`T::try_make(s.raw()).expect(..)`) or a construction that skips validation on the author's
word. `Within` proves the subset at compile time, so the conversion has no branch and no panic path.

A proc macro sees only its own item: the target cannot read the source's domain at expansion. So every wrapper publishes
what it can hold, reached through the type that another type's generated code names, in constants rustc evaluates, from
any crate. The same items serve every proof over another type's values: `Within`, `typekin` friends (ADR 0025),
`Rescale` (ADR 0027), and packed fields (ADR 0029).

## Decision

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
  (its protocol trait under the `checked` profile, which keeps `of`, is ADR 0008's and ADR 0024's).
- **Conversion.** `T::of(s)` converts through the source's raw value: a wrapper's `raw()` (ADR 0018), a primitive's own
  value, cast `as` the target's raw type. The cast is lossless because the proof includes the target's raw range. An
  explicit conversion beside `Within` is an error
  (`` `Within` converts through the source's raw value; write `_(Percent)` ``). A friend that is no typekin type proves
  itself through one it converts into, `_(Foo) via Bar -> Within` (ADR 0025).
- **Sources** are integral wrappers, bitflag value types, packed records, and primitive integers. A float source is an
  error (`` `Within` supports integer sources only ``); float targets and text reject the capability; the bitflag root
  rejects it (`` `Within` belongs in the nested `integral = [...]` friend list ``), whose value types take it (ADR
  0028). `_(Self)` or the type's own name fails with `a type is always within itself; remove this friend`.
- **Beside the `typekin` marker** it is an error: `Within` is the marker plus the requirement that nothing is left to
  check (ADR 0025).
- **Construction.** The proven constructor (the carrier's `within`, ADR 0001) skips validation, writes through the same
  storage path as every constructor (ADR 0012), and keeps `debug_assert!(…, "typekin within proof violated")`. The
  friend's `make` carries the doc line "Cannot fail validation: every value of the source lies in the target's domain."
  The proof is forced in the friend's seal conversion, which `Make`, `Rel`, and `Math` share. A wrapper source the proof
  cannot trust (Trust and soundness, below) is validated there instead.

### What a source publishes

A type path is all one expansion knows of another typekin type, and only the type system resolves it: a renamed import,
an alias, or a re-export leads to the type but not to its hidden module (ADR 0013). So every typekin type carries
exactly one item for other expansions, its handle, and everything they read hangs off it:

``` rust
mod __percent {
    pub struct Percent(u8);
    pub struct PercentItems;                          // the carrier: typekin's, unnameable outside
    impl Percent {
        #[doc(hidden)]
        pub const __TYPEKIN: PercentItems = PercentItems;
    }
    impl PercentItems {
        pub const fn within_table(&self) -> ::core::option::Option<[bool; 256]> { … }
        pub const fn voucher(&self) -> ::core::option::Option<::typekin::proof::Voucher<Percent>> { … }
        // …
    }
}

// in another expansion, however `Percent` was imported:
const _: () = { let table = Renamed::__TYPEKIN.within_table(); … };
```

- **The carrier** is `{Type}Items` (names table), a zero-sized `pub` struct declared in the hidden module beside the
  item, with the item's generic parameters and bounds (`PhantomData<fn() -> (…)>`, so it adds no auto-trait or variance
  constraint). Only typekin declares items on it, and no caller can name it: the module is private, and an inherent impl
  through a projection is E0118. Its items therefore take no prefix and collide with nothing.

- **The handle** `__TYPEKIN` is the one associated item typekin adds to a type beyond its API (ADR 0018): a
  `#[doc(hidden)] pub const` of the carrier. A consumer reads `<Src>::__TYPEKIN.item(…)`; the items are `const fn`
  methods taking `&self`, so they evaluate in constants on stable and on the `rust-version`, generic sources included
  (`Src::<T>::__TYPEKIN`).

- **What it publishes** (integer types; text's are ADR 0025's and ADR 0032's, `text_values`, `text_length`,
  `text_chars`, `text_owner`):

  +-------------------------+-------------------------------------------------------------+------------------------------+
  | Method                  | Returns                                                     | Meaning                      |
  +=========================+=============================================================+==============================+
  | `within_raw()`          | `(bool, u32)`                                               | whether the raw type is      |
  |                         |                                                             | signed, and its bits         |
  +-------------------------+-------------------------------------------------------------+------------------------------+
  | `within_form()`         | `Option<(u128, &'static [(u128, bool, u128, bool, u128)])>` | the values the type can hold |
  |                         |                                                             | as a form: a modulus and     |
  |                         |                                                             | pieces (below); per pointer  |
  |                         |                                                             | width where it differs;      |
  |                         |                                                             | `None` where there is no form|
  +-------------------------+-------------------------------------------------------------+------------------------------+
  | `within_no_form()`      | `&'static str`                                              | why `within_form` is `None`  |
  |                         |                                                             | (per pointer width); empty   |
  |                         |                                                             | where it is `Some`           |
  +-------------------------+-------------------------------------------------------------+------------------------------+
  | `within_table()`        | `Option<[bool; 256]>`                                       | for an 8-bit raw type,       |
  |                         |                                                             | whether the type can hold    |
  |                         |                                                             | each value (offset by 128    |
  |                         |                                                             | when signed); `None` for a   |
  |                         |                                                             | wider raw type or where      |
  |                         |                                                             | validation cannot run in a   |
  |                         |                                                             | constant                     |
  +-------------------------+-------------------------------------------------------------+------------------------------+
  | `within_read(raw)`      | `Option<Type>`                                              | the wrapper built from a raw |
  |                         |                                                             | value another typekin type   |
  |                         |                                                             | stored, `None` where         |
  |                         |                                                             | validation rejects it        |
  +-------------------------+-------------------------------------------------------------+------------------------------+
  | `voucher()`             | `Option<::typekin::proof::Voucher<Type>>`                   | whether the type vouches for |
  |                         |                                                             | what it publishes (below)    |
  +-------------------------+-------------------------------------------------------------+------------------------------+

- **Form pieces.** Each piece of `within_form()` is `(residue, lo_negative, lo, hi_negative, hi)`, holding
  `lo, lo + modulus, …, hi`, its ends in sign and magnitude (zero never negative); the pieces are sorted by
  `(residue, lo)`.

- **What they describe.** The API domain, `domain`, never `refine` (ADR 0006): it over-approximates every value the type
  holds, so a dependent's proof stays sound when `refine` changes. With a visible value field the form is every raw
  value (sound, proves nothing) and the table all `true`; so is a type without validation. A packed record's form is the
  hull of its claimed bits, `0..=` their mask, since unclaimed bits are zero (ADR 0029). The table runs the root's
  callbacks only, and is published only where they are const-callable.

- **`within_read`** validates as `try_make` does and returns `Option<Type>` whatever the source's `error`, so a packed
  record reads each wrapper field through one signature. It is `const` exactly where `try_make` is (ADR 0010: it loses
  `const` under `konst = read` beside callbacks). It is the only published constructor, and it validates.

- **The value** is read through `raw()`, which every wrapper has under that name (ADR 0018); there is no separate
  accessor for proofs.

- **Who publishes.** Every integer wrapper: integral and every fixed-profile entry point, `nominal` included (ADR 0014),
  bitflag value types, and packed records, in their integral core. A float's carrier holds only its own helpers and
  publishes nothing; a float named as a source fails to compile (no method `voucher`). No flag withdraws the items.

- **A cross-crate interface, not documented API.** Other crates' generated code calls the methods, so they are `pub`;
  the handle is `#[doc(hidden)]`, and the carrier, in the private module, shows in no documentation. The formats are
  documented once, in the `integral` and `text` macros' documentation (ADR 0030), as the contract between typekin
  expansions. Constants a target computes for itself (`WITHIN_PROOF_{n}`, `IMPLIED_{n}`) are private items of its own
  carrier: no other type reads them.

- **Who vouches** (`typekin-rt/src/proof.rs`, re-exported as `typekin::proof`; feature-free, the one part of the runtime
  every expansion uses). The published items alone prove nothing: a hand-written type can declare its own `__TYPEKIN`
  with the same methods and lie. Trust is a token:

  ``` rust
  pub struct Voucher<T: ?Sized>(PhantomData<fn() -> T>);  // private field
  impl<T: ?Sized> Voucher<T> {
      /// # Safety
      /// `T`'s published domain must hold every value a `T` can hold.
      pub const unsafe fn new() -> Self { … }
  }
  ```

  Under `unsafe_code = allow` the carrier's `voucher()` returns `Some(unsafe { Voucher::new() })`, written through
  `zz_lib::unsafe_block` at the type's name (U8, ADR 0011), so a `#![forbid(unsafe_code)]` crate is told there; under
  `deny` it returns `None`. A target decides in a constant, binding the token to the source it names:
  `let voucher: Option<Voucher<Src>> = <Src>::__TYPEKIN.voucher(); voucher.is_some()`, which rustc folds. A look-alike
  must write `unsafe` to mint its own token, and cannot hand out another type's (`Voucher<Foo>` is not `Voucher<Bar>`,
  E0308). A source without a handle fails to compile (no associated item `__TYPEKIN`). Text types do the same for their
  `text_*` items.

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

### The proof

- **One subset check.** `domain/within_const.rs` holds one plain stable `const fn` subset check over sign-magnitude
  values (`within_subset`), with a walk budget of `WITHIN_BUDGET = 65_536` steps, far below rustc's
  `long_running_const_eval`. Typekin compiles it for primitive sources and emits its text, items private, into each
  target's `const _` scope for rustc: the parts the target calls (ADR 0038's proof engines), the message helpers alone
  where no form is compared (primitive sources' tables, `refine`, `Rescale` hulls); an `rt` target imports the same file
  from `rt::within` (ADR 0038). The engine's items carry no prefix: no caller name reaches the scope they are emitted
  into (ADR 0013).
- **Primitive sources** are decided at expansion (the macro sees both sides): the source's whole range per width against
  the target's form. A refutation is an error at the friend with the least counterexample. Where the target has no form
  (callbacks) and the source is 8-bit, rustc decides instead by running the target's validation on all 256 values, if
  that validation is const-callable; otherwise the friend fails with `cannot prove …` and the reason.
- **Wrapper sources** are proven in a private associated constant of the target's carrier, `WITHIN_PROOF_{n}`, that
  rustc evaluates:
  - the **table tier** when the source publishes a table and the target's validation is const-callable: every value the
    table admits must fit the target's raw range and pass the target's own validation, callbacks included. The table is
    used even where a form exists: it is exact by construction, independent of the analyzer;
  - otherwise the **form tier**: the source's `within_form()` against the target's form at the compiled width, with the
    shared check; a missing form on either side fails with its reason.
  - Both tiers are written once per target, in the carrier's private `const fn within_check` (names table), which takes
    the source's `within_table()`, `within_raw().0`, `within_form()`, and `within_no_form()` and the messages' heads;
    each proof constant is one call of it (an 8-bit primitive source passes its full table). The table tier checks with
    the target's `is_valid` (ADR 0001). A generic target's free proof (below) keeps the tiers inline, since it names
    neither `Self` nor the target's parameters.
- **Target side.** The target's form is its accepted validation (`refine` included, ADR 0006), so a target with
  callbacks proves only through the table tier. Under `konst = read` a target's callbacks are not const-callable, so a
  target with callbacks cannot prove a wrapper source (ADR 0010).
- **Forcing.** Non-generic targets force each proof during `cargo check` (`const _: () = TItems::WITHIN_PROOF_0;`). A
  generic target's proof that names none of its parameters (nor `Self`), neither in the domain source nor, for the table
  tier, in the target's validation, is a free `const _: () = …;` holding the proof itself, so `cargo check` reports it
  too; any other generic proof is forced in the friend's conversion, so `cargo build` reports it where the conversion is
  instantiated.
- **Failures** follow ADR 0007's format (`Byte not within Positive: value not in 1..: 0`); a missing form appends its
  `within_no_form()` reason after `cannot prove Wide within Narrow:`.

### Trust and soundness

- A vouched source's published values are trusted. A source value built outside its domain by user `unsafe` code is not
  checked again in release builds.
- An unvouched source (`unsafe_code = deny`, or a look-alike) is never trusted: the seal conversion validates its raw
  value against the target, panicking with the target's ingress message (`Present: value not in 1..=100`); rustc folds
  the check away for vouched sources. Under `checked`, which may not panic (ADR 0008), the proof constant rejects the
  source at compile time instead: `Level not within Whole: published domain not vouched for`. Primitive sources are
  unaffected.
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
  included); its control pairs the same casts with validating friends, which must still differ (ADR 0040).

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

- **The handle and the token.** On 2026-12-15, in scratch crates on rustc 1.97 (the `rust-version`) and the nightly
  above: `Renamed::__TYPEKIN.within_table()` through a renamed import, `Gen::<T>::__TYPEKIN.within_read(…)` in a generic
  `const fn`, and an array length from a handle method all evaluated in constants; a caller's inherent `WITHIN_TABLE`
  and `within_read` on the type compiled beside the carrier's. Across three crates, a genuine type's `Voucher` proved a
  source in a `#![forbid(unsafe_code)]` target; a look-alike minting its own failed there (`usage of an unsafe block`),
  and one returning a genuine type's `Voucher<Foo>` for itself failed with E0308.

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
  original design; the single `const fn` that typekin both compiles and emits replaced it.

- **A required runtime helper crate for the proof.** Every helper the const proof needs is emitted at the target site;
  the runtime is never a required dependency, and under `with = rt` it holds the same file (ADR 0038).

- **A construction path of its own for proven values** (`new_unchecked` written into `_within`). `_within` uses the
  storage path every constructor uses, so `unsafe_code` alone decides whether `unsafe` appears, and under
  `unsafe_code = deny` a proof bug cannot become undefined behavior.

- **No check on proven paths.** The `debug_assert!` stays as a safety net for analyzer bugs, free in release.

- **A new configuration key.** As a capability it reuses friend parsing, `of`, and `Make` routing. The name `Within`
  reads as "source is within target" and avoids `core::ops::Sub`.

- **A generated `From`.** Friendship is not `From` (`PHILOSOPHY.md`); users write a one-line `From` that calls `of`.

- **A generated narrowing `TryFrom` the other way.** Expected rejection belongs to user-written `TryFrom`.

- **A user conversion function.** `Within` converts through the source's raw value (ADR 0025 owns this rejection).

- **Floats, and `point` over a float.** Float rounding and NaN need a separate design.

- **A capability trait for `Within`.** It only alters `Make` routing.

- **A flag withdrawing the items (`without = within_source`), turned off by `nominal`.** Published items are API the
  author may not want: dependents compile against the domain they describe, and their names are taken on the type. But a
  colliding user item is cheaper to rename, the flag was the only reason `nominal` needed a special case, and a
  `nominal` value's raw value is readable through `raw()` anyway.

- **Hidden, versioned names** (`__TYPEKIN_WITHIN_V1_*`, `__typekin_within_v1_read`, `__TYPEKIN_TEXT_V1_*`,
  `#[doc(hidden)]`). Implemented first and removed (`669e0b1`): they had to be `pub` for other crates, so they were
  public API pretending to be internal. The hidden raw accessor beside them is ADR 0018's. The carrier takes their place
  differently: the items are `pub` because other crates call them, but they are no longer the type's own associated
  items, so they cost the type no names, and the one hidden item, the handle, says what it is.

- **Public, documented inherent items on the type** (`WITHIN_RAW`, `WITHIN_FORM`, `WITHIN_NO_FORM`, `WITHIN_TABLE`,
  `within_read`; text's `TEXT_VALUES`, `TEXT_LENGTH`, `TEXT_CHARS`, `TEXT_OWNER`). The design until 2026-12-15, replaced
  by the handle. They took names in the type's inherent namespace, which is crate-wide: a caller's own
  `impl Port { fn within_read(..) }` anywhere in the crate collided (E0592), every bitflag variant of one of their names
  had to be rejected, and the type's documentation carried a proof interface its users never call.

- **`Published`, `Vouched`, `Trust`, `VouchedBy`, `Unvouched`, and `vouched::<S>()` in `typekin::proof`.** The design of
  2026-12-14 until 2026-12-15: every integer and text type implemented `Published { type Trust; }` and, under
  `unsafe_code = allow`, `unsafe impl Vouched`. Replaced by `Voucher`: a type with an `unsafe` constructor instead of
  shared traits, which typekin keeps out of generated code (a trait impl per type, coherence rules, and the bound
  `S: Published` in every proof), with the same guarantee: only an `unsafe` block makes a type vouched, and the token
  names the type it vouches for.

- **A trait from the handle to the carrier** (`<Port as typekin::proof::Published>::Items`, the carrier's items read
  through the projection). It works (verified: a projection reaches the carrier's inherent `const fn`s on stable, and a
  caller's inherent impl through the projection is E0118), but it is a shared trait in every expansion; the user ruled
  shared traits out. The handle constant reaches the same carrier without one.

- **An inherent associated type on the type** (`Port::Items`). Unstable (`inherent_associated_types`).

- **Free items in the hidden module for each published value** (`__port::WITHIN_TABLE`). A consumer cannot find the
  module from the type path it was given: a renamed import (`use x::Port as Renamed`), an alias, or a re-export in
  another module or crate leads to the type but not to `__port`, and a proc macro cannot resolve names.

- **A `{Type}Proof` module holding the items, its name configurable.** A consumer only sees the source as written
  (`Port`) and cannot resolve where it lives, so it would read `PortProof::…`, and every consumer would import
  `PortProof` beside `Port` or name the source by its path. A proc macro cannot place the module at the crate root (only
  `#[macro_export]` macros go there), and a consumer could not name another crate's root anyway. Associated items are
  reached through the type itself, with no import.

- **A trait linking the type to its proof items** (`<Port as Published>::Proof`). The trait would have to live in a
  crate every consumer depends on; the runtime is never a required dependency, and a new required crate would be one in
  all but name. (`typekin::proof` later became that exception for trust alone; it now holds the `Voucher` type and no
  trait.)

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
    the target's author cannot audit who builds its values. The only published constructor, `within_read`, validates.

  - *The published items become a wider cross-version interface.* Crates in one graph may use different typekin versions
    (semver-incompatible ones coexist). The source-side form adds the accepted-domain items and the unchecked
    constructor to the interface that already crosses crates, so every later change of meaning needs a parallel one.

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
    needs the target's per-conjunct implication items (`__TYPEKIN_IMPLIED_{n}`, computed inside the target for its named
    friends) as a third cross-crate interface, and its panic path would have to follow whether the target is `checked`.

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
- Every integer type, `nominal` included, can be a `Within`, `typekin`, and `Rescale` source. The proof interface costs
  the type one hidden associated constant, `__TYPEKIN`; a caller item of that name collides. The type's documentation
  shows none of it.
- No wrapper publishes an accepted-domain form or an unchecked constructor; dependents see `domain`, and narrowing
  `refine` never breaks them.
- A wrong form or subset check can break the domain invariant (undefined behavior under `unsafe_code = allow`): keep the
  forms, the tables, and `contains` agreeing and the differential tests exhaustive.
- Tests: `typekin-macros/src/ztests/e2e/test_within.rs` (with `fx_within.rs`; construction, refutations, `via`,
  `typekin` friends), `typekin-macros/src/ztests/e2e/test_rt_within.rs` (the runtime's engine),
  `typekin-macros/src/ztests/e2e/test_within_asm.rs`, compile-fail cases for refuted, unprovable, other-crate,
  pointer-width, and generic targets and for `of` under `checked`, `typekin-macros/src/ztests/unit/t_domain_within.rs`
  (forms against `contains`), and `typekin-macros/src/ztests/unit/t_integral_within.rs` (diagnostics and tokens).
