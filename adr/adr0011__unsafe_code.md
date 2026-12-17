# ADR 0011: Generated `unsafe` code (`unsafe_code`), and where UB can arise

- Status: Accepted (implemented; the 2026-12-17 revisions are not yet implemented: U8, floats taking the key, the
  per-crate default, and the `TYPEKIN_NO_UNSAFE` kill switch)
- Date: 2026-11-28 (revised 2026-12-12; 2026-12-14: U8 `unsafe impl Vouched`, `text` takes the key; 2026-12-15: `packed`
  takes it; 2026-12-17: U8 is `unsafe { …vouched() }` in the `Kin` trait impl's `DOMAIN`, every float type takes it, the
  default comes from the declaring crate's `[lints.rust] unsafe_code`, and `TYPEKIN_NO_UNSAFE=1` forces `deny`)
- Related: `typekin-macros/src/integral/cfg.rs` (`UnsafeCode`, `WrapperWide::unsafe_code`),
  `typekin-macros/src/integral/storage.rs` (`Cfg::generates_unsafe`, `Cfg::assumed_hull`, `Cfg::settle_as_ref`,
  `Cfg::settle_pattern_storage`, `StoragePlan`), `typekin-macros/src/integral/compute.rs` (`Maker::unproven`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`unsafe_block`), `Cargo.toml` (`rust-version`),
  `typekin-macros/src/ztests/unit/t_domain_prover.rs`, `typekin-macros/src/ztests/e2e/test_miri.rs`,
  `typekin-macros/src/ztests/e2e/test_storage_asm.rs`, `typekin-macros/src/ztests/e2e/asm_case_storage.rs`,
  `xscript/storage_asm/compare.py`; ADR 0005, ADR 0006, ADR 0008, ADR 0009, ADR 0010, ADR 0012, ADR 0018, ADR 0025, ADR
  0026, ADR 0039, ADR 0040

## Context

Typekin knows each wrapper's domain; rustc and LLVM do not. Closure proofs (ADR 0005) remove typekin's own checks, and
the choice of storage (ADR 0012) tells LLVM a range without `unsafe`. Some optimizations have no safe form:

- assuming the domain's hull on a read of a primitive field, at any hull size;
- removing the zero test of `NonZero` construction after validation;
- building enum storage without a `match`, which LLVM compiles to a table (ADR 0012);
- a pattern-type field (nightly);
- borrowing the raw value out of `NonZero` storage.

Some of these rest on typekin's analyses of the domain (the hull, the zero probe, the closure proofs): a mistake there
is undefined behavior in every consumer's release build. A compiler is in the same position, and the same answer
applies: the analyses are verified once, in typekin's own tests, rather than trusted unchecked or checked again in every
consumer's expansion.

The places where an invalid value becomes undefined behavior must be known and documented, with and without these forms.

## Decision

### The key

- **`unsafe_code = allow | deny`**, a wrapper-wide root key. It mirrors rustc's `unsafe_code` lint and is no overlay
  setting. Under `allow`, typekin emits `unsafe` wherever it buys code that no safe form gives; under `deny` the output
  is fully safe.

- **The default is the declaring crate's** (`WrapperWide::unsafe_code`): as written on the type, else the crate's
  default. Until the 2026-12-17 revision that default is always `allow`. Revised 2026-12-17, not yet implemented:
  typekin reads `[lints.rust] unsafe_code` of the crate's `Cargo.toml` (at `CARGO_MANIFEST_DIR`), following
  `[lints] workspace = true` to `[workspace.lints.rust]` of the workspace root. Any level but `allow` (`warn`, `deny`,
  `forbid`) makes `deny` the default for every typekin type of that crate; `allow`, or no entry, keeps `allow`. The
  per-type key overrides it either way. Changing `[lints]` changes rustc's arguments, so the crate recompiles and its
  types expand again.

  ``` toml
  [lints.rust]
  unsafe_code = "forbid"   # every typekin type of this crate defaults to `unsafe_code = deny`
  ```

- **The `TYPEKIN_NO_UNSAFE` kill switch** (2026-12-17, not yet implemented). An environment variable set by whoever
  builds: CI, a certification build, or the workspace's own `.cargo/config.toml` `[env]`, which Cargo reads only for the
  build at hand, never for dependents, so a published crate cannot impose it. `typekin-macros/build.rs` prints
  `cargo:rerun-if-env-changed=TYPEKIN_NO_UNSAFE`, accepts only unset or `1` (any other value fails the build with a
  clear message), and sets a `cfg` the proc macro reads at its own compile time; changing the variable rebuilds
  `typekin-macros` and so re-expands every dependent. Set to `1`, every typekin type of every crate in that build,
  dependencies included, expands as `unsafe_code = deny`, whatever its key or its crate's manifest says. Precedence:
  `TYPEKIN_NO_UNSAFE`, then the per-type key, then the manifest default, then `allow`. A per-type `unsafe_code = allow`
  under the switch is overridden, not rejected: a deliberate, documented exception to "unsupported combinations produce
  a targeted diagnostic", because a switch that failed dependencies' builds would be unusable. Requests that exist only
  with `unsafe` (`storage = pattern`, an explicit `with = as_ref` on `NonZero` storage) stay errors, as under `deny`,
  and the message names the variable when it is the cause:

  ``` text
  storage = pattern needs unsafe_code = allow, but TYPEKIN_NO_UNSAFE=1 is set for this build
  ```

  Its costs are those of `deny` on every type: narrow storage loses its enum, so `Option<T>` may grow; types stop
  vouching (U8), so `Within`, `typekin` friend and `packed` targets validate at run time; unchecked reads and arithmetic
  become checked. Development and certification builds therefore differ, and CI should run the tests with the variable
  set too. The runtime (`typekin-rt`) contains no `unsafe`, and `typekin-proof` only declares the `unsafe fn vouched`
  builder, which nothing calls under the switch. It is no Cargo feature and changes no mode (ADR 0041).

- **Where the key is taken.** Integral and its fixed-overlay entry points, the bitflag root, which forwards it to its
  value type (`WrapperWide::embed`), and `text` and `packed`, where it decides only U8 (their output has no other
  `unsafe`). A type takes a key exactly where it uses it and lets its value be chosen there, so the key is an error in
  bitflag's nested `integral = [..]` (`REJECTIONS`; the root decides). `Cfg::generates_unsafe` decides: integers under
  `allow`. Floats reject it until the 2026-12-17 revision (`Cfg::check_kind_settings`); with float domains published
  (ADR 0026) they take it, where it decides only U8, as for `text` and `packed`.

  ``` text
  float types generate no `unsafe` code; remove `unsafe_code`
  unsafe_code belongs on the bitflag root, not in integral = [..]
  ```

  The first message goes with the revision.

### The invariant every form rests on

- **Every use rests on a fact that holds in every build:** a validation that has run, a range test beside the form (U5),
  std's layout (U7), or a closure proof with written evidence (ADR 0005). Hence:
  - a `typekin` friend's value outside its published domain (possible only through user `unsafe`, ADR 0025) is undefined
    behavior in the target where the source vouches for that domain (U8); an unvouched source's value is validated;
  - under the `checked` overlay nothing is proven (ADR 0008), so U3 never applies there.
- **The analyses are verified once.** The closure prover, `fits_in` (U3), the intervals and the hull the reads assume
  (U1), and the zero probe (U2) are checked in typekin's own tests against a reference evaluator written on Rust's own
  arithmetic, on every domain of one and two intervals of narrow types and on sampled domains of wide ones
  (`t_domain_prover`, ADR 0005).
- **Assumed facts are pure and cheap, never callbacks.** An assumed expression that contains a call may stay in the code
  (probe: LLVM ignores `assert_unchecked(x % 3 != 0)`). U1 assumes the accepted domain's hull (ADR 0006), never a
  `valid` callback.
- **Debug builds still check.** Each form tests or `debug_assert!`s its fact first
  (`"typekin storage invariant violated"`, `"typekin proof violated"`, or the storage's own failure message), and the
  `debug_assert!` in `_proven` and `_within` stays (ADR 0005, ADR 0026).
- **Generated `unsafe` is written at the annotated type's name** (`zz_lib::unsafe_block`), so rustc's `unsafe_code` lint
  sees it (below), and carries a `// SAFETY:` comment naming the fact.

### The forms

+----------------------------------------------------+-----------------------------------+---------------------------+
| Form                                               | Where                             | Replaces                  |
+====================================================+===================================+===========================+
| U1 `assert_unchecked(hull)` on every read of the   | primitive, `NonZero`, niche, and  | nothing: tells LLVM the   |
| private field (`StoragePlan::extract`)             | narrow storage without its enum,  | range at each read, as    |
|                                                    | where the accepted domain has one | enum storage, narrow      |
|                                                    | hull at every pointer width,      | storage's enum, and       |
|                                                    | narrower than the raw type, at    | pattern storage do        |
|                                                    | any size (`Cfg::assumed_hull`)    | through their type (those |
|                                                    |                                   | assume nothing)           |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U2 `NonZero::new_unchecked`                        | `NonZero` and niche storage       | the safe constructor's    |
|                                                    | writes after validation, a proof, | zero test                 |
|                                                    | or a `Within` proof               | (`storage_expression`)    |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U3 `unchecked_add`/`sub`/`mul`                     | operations proven free of         | `wrapping_*` (`int`: the  |
|                                                    | overflow (ADR 0005)               | raw operator); adds       |
|                                                    |                                   | LLVM's no-wrap facts      |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U5 a range test, then `transmute` from the raw     | enum storage writes               | the safe `match`, which   |
| value                                              | (`__typekin_store`); narrow       | LLVM compiles to a jump   |
|                                                    | storage's enum, after validation  | or lookup table (ADR      |
|                                                    | or a proof, from the narrowed     | 0012)                     |
|                                                    | value (range test in debug builds |                           |
|                                                    | only)                             |                           |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U6 `transmute` into and out of a pattern type      | pattern storage                   | the hull at any size,     |
|                                                    | (`storage = pattern`, ADR 0012)   | with no read-side         |
|                                                    |                                   | assumption                |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U7 a pointer cast from `&NonZero<T>` to `&T`       | `AsRef<raw>` on `NonZero`         | the missing borrow: under |
|                                                    | storage                           | `deny` there is no        |
|                                                    | (`StoragePlan::extract_ref`)      | `AsRef<raw>` on `NonZero` |
|                                                    |                                   | storage                   |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U8 `unsafe { … .vouched() }` building the          | every integral wrapper (bitflag   | an unvouched domain:      |
| `DOMAIN` of the type's `IntKin`, `FloatKin`, or    | value types, packed cores), every | targets validate the      |
| `TextKin` impl (`zz_lib::unsafe_block`; ADR 0026)  | float, and every text type        | source's values (ADR 0026)|
+----------------------------------------------------+-----------------------------------+---------------------------+

- **U1** reads the field, tests the hull with `debug_assert!`, then `assert_unchecked`s it. Bitflag value types assume
  nothing on reads. Like rewritten storage, U1 needs a value field the wrapper owns (`Cfg::owns_value`: private, hidden
  (ADR 0013), and declared by typekin, so not a bitflag value type the user declares), and so do U3 and `_proven` with
  every check a proof removes (`sequential`'s overflow and `Neg` tests, `saturating`'s zero divisor): a visible field
  can hold any raw value, so there every operation validates its result.
- **U2** writes `new_unchecked` of the (niche-encoded) value after a debug-build zero test that panics with the
  storage's message. Under `deny` the write is `NonZeroX::new`; ADR 0012 decides what its `None` does.
- **U3** (`Maker::unproven`) emits `debug_assert!(lhs.checked_op(rhs).is_some(), "typekin proof violated")` first. It
  covers `+`, `-` and `*`.
- **U5** on enum storage keeps the range test in every build: `__typekin_store` returns `None` outside the hull, and
  only the variant is built by `transmute`. Under `deny` the store is a `match`. Narrow storage's enum tests the hull in
  debug builds only (the row above); under `deny` narrow storage stores the plain narrow primitive.
- **U6** writes test the hull only in debug builds and panic with the storage's message; reads `transmute` back, which
  is always sound since every value of a pattern type is a value of its raw type. Both are valid in `const fn`. LLVM
  learns the range from the type at every load and parameter, so reads assume nothing.
- **U7** borrows the `NonZero` and casts the reference to `&T`: sound because `NonZero<T>` is `#[repr(transparent)]`
  with a documented same-layout guarantee, and every `NonZero<T>` value is a valid `T`. A `debug_assert!` compares the
  borrow with `get()`.
  - Under `deny`, `AsRef` is off by default on `NonZero` storage, and an explicit `with = as_ref` is an error
    (`Cfg::settle_as_ref`):

    ``` text
    as_ref cannot borrow the raw value of NonZero storage under `unsafe_code = deny`; use `unsafe_code = allow` to
    borrow it by a pointer cast, or `without = non_zero` to store the primitive
    ```

  - **U7 is temporary.** `impl From<&NonZero<T>> for &T` (`more_from_nonzero`) is stable in 1.101 (`since = "1.101.0"`
    in nightly 1.102's `core`). Once `rust-version` (1.97) reaches 1.101, the borrow becomes that conversion, U7 is
    retired, and `deny` gets `AsRef<raw>` too. The emitter records the change beside the cast.
- **U8** (2026-12-17, not yet implemented) builds the type's published domain with the `unsafe` builder `vouched()`, in
  one `unsafe` block holding the `DOMAIN` constant of its `typekin::proof` trait impl (`IntKin`, `FloatKin`, `TextKin`;
  ADR 0026): the promise that every value safe code can obtain lies in the published domain, on which proof-dependent
  targets skip validation and assume the value. The promise holds because typekin generated both the domain and every
  constructor; the facts are the ones the forms already verify. The trait is safe and its signature binds the domain to
  `Self`, so the block is the one `unsafe` site per type. Under `deny` the domain is built without `vouched()` and
  published unvouched. Until then U8 is `unsafe impl Vouched` (`type Trust = VouchedBy<Self>`, `zz_lib::unsafe_impl`).
- **`unsafe` core methods are never forwarded** as API (ADR 0018), even where typekin uses them internally.

### What `deny` restores

`NonZeroX::new` and `get()`, `wrapping_*` and rustc's own division checks, enum storage built by `match` (opt-in there,
ADR 0012), narrow storage as the plain narrow primitive with its cast tested in every build (no enum, so no niche), no
pattern storage (it is an error), no `AsRef<raw>` on `NonZero` storage, and no assumption on reads.

### Where UB can arise

+----------------------------+-----------------------------------+----------------------------------------------------+
| Source of an invalid value | `unsafe_code = allow` (default)   | `unsafe_code = deny`                               |
+============================+===================================+====================================================+
| A wrong proof: closure,    | UB in release; debug builds panic | release stores the invalid value silently; a write |
| `Within`, `Rescale`,       | first at the form's or            | that `NonZero`, niche, enum, or narrow storage     |
| saturation, or one that    | `_proven`'s/`_within`'s           | cannot hold panics (`zero cannot be stored`,       |
| removed a check (an        | `debug_assert!`                   | `value outside the stored range`)                  |
| analyzer bug)              |                                   |                                                    |
+----------------------------+-----------------------------------+----------------------------------------------------+
| A `typekin` friend's value | from a vouched source: UB, at     | from a vouched source: trusted (ADR 0025), the     |
| outside its published      | construction (U2, U5, U6) or at   | target may store an invalid value; a write the     |
| domain (only through user  | the first read (U1). An           | storage cannot hold still panics. An unvouched     |
| `unsafe`), taken through a | unvouched source's value is       | source's value is validated                        |
| domain-aware friendship    | validated (ADR 0026)              |                                                    |
+----------------------------+-----------------------------------+----------------------------------------------------+
| User `unsafe`              | UB for any value outside the      | primitive and narrow storage: an invalid but       |
| (`transmute`, FFI,         | assumed hull, at the first read   | defined value. `NonZero` and niche storage: a      |
| `bytemuck`) of an invalid  | (U1), and for any value the       | stored 0 is UB (Rust's validity invariant). Enum   |
| raw value                  | storage type cannot hold          | storage: any value outside the hull is UB          |
+----------------------------+-----------------------------------+----------------------------------------------------+
| A visible value field      | no UB: no form and no proof       | the same                                           |
| (`pub`, `pub(crate)`)      | applies to a field the wrapper    |                                                    |
| holding an invalid raw     | does not own (`Cfg::owns_value`), |                                                    |
| value                      | so operations validate their      |                                                    |
|                            | results and `sequential` keeps    |                                                    |
|                            | its checked arithmetic            |                                                    |
+----------------------------+-----------------------------------+----------------------------------------------------+

Under `deny`, every typekin write of `NonZero` storage goes through `NonZeroX::new`, refused or panicking (ADR 0012), so
zero in `NonZero` storage is UB there only through user `unsafe`.

### What answers the objections to `assert_unchecked`

ADR 0005 rejects `assert_unchecked(valid(raw))` on every read for three reasons: `unsafe` on every access, possible
pessimization of unrelated code, and correctness invisible to tests. U1 differs (the hull, a pure fact, never a
callback), and each objection is answered: the hull is verified against membership value by value (`t_domain_prover`);
the assembly suite compares every form against hand-written code and requires the default never to be longer than the
`deny` output (ADR 0040); Miri runs over the forms (ADR 0039); and `deny` restores the safe output.

### `#![forbid(unsafe_code)]` in the consumer

rustc's `unsafe_code` lint skips what an external macro's own spans cover, so `unsafe` written at the macro's spans
passes `#![forbid(unsafe_code)]` unseen. Typekin writes every generated `unsafe` block's keyword and braces at the
annotated type's name (`zz_lib::unsafe_block`, and until the 2026-12-17 revision `zz_lib::unsafe_impl` for U8; a
bitflag's at the enum's name), so the lint reports it there (for U8 "usage of an `unsafe` block", until the revision
"implementation of an `unsafe` trait"), once per type. A consumer that forbids or denies `unsafe` code in its manifest
(`[lints.rust] unsafe_code`, also through `[workspace.lints.rust]`) gets `unsafe_code = deny` on every typekin type by
default (the 2026-12-17 revision; until then it sets the key on each type). `#![forbid(unsafe_code)]` written in the
crate root is invisible to a proc macro: such a crate sets the manifest table, the per-type key, or builds with
`TYPEKIN_NO_UNSAFE=1` (which also covers its dependencies), and rustc still reports each generated `unsafe` at the
type's name otherwise. Typekin emits no `allow(unsafe_code)`, which `forbid` would itself reject. Fixture cases:
`FORBIDDEN_DEFAULT_UNSAFE`, `FORBIDDEN_PROVEN_UNSAFE`, `FORBIDDEN_BITFLAG_UNSAFE` (rejected),
`FORBIDDEN_UNSAFE_CONSUMER` (compiles with `unsafe_code = deny`), and, with the switch, a type declaring
`unsafe_code = allow` that compiles under a crate-root `#![forbid(unsafe_code)]`.

## Evidence

- **Assembly** (ADR 0040, the `STORAGE` case, rustc nightly, x86-64): U1, U5 and enum storage, an index without a bounds
  check, a divisor without a zero test and a validation that folds, each identical to hand-written code at opt-levels 1,
  2, 3, s and z; `unsafe_code = deny` controls keep their checks; the default is never longer than the `deny` output. U6
  and niche storage results are in ADR 0012.
- **Why U5 exists** (`STORAGE_MATCH_OPERATIONS`, rustc 1.102.0-nightly 2026-12-10, x86-64): enum storage over `1..=200`
  on a `u32`, built from a `u8`, equals a hand-written range test under the default, and keeps a lookup-table load under
  `deny`'s `match`, at opt-levels 1, 2, 3, s and z. The table depends on the hull: `..=255` on a `u16` from a `u8` keeps
  one too, while `..=100` on a `u32` from a `u8` folds both ways. When the pair matches, U5 buys nothing and can go.
- **The analyses** (`t_domain_prover`, ADR 0005): no counterexample on every domain of one and two intervals of narrow
  types or on sampled wide ones; mutated rules make the sweeps fail.
- **U3 tokens**: `t_proof`. **Diagnostics**: `t_integral` (and the float, text, bitflag and packed rejections).
- **U3 under `int`** (`xscript/storage_asm/compare.py`, rustc 1.102.0-nightly cb1dc3302 2026-12-11,
  x86_64-unknown-linux-gnu, `--release` with one codegen unit at opt-levels 1, 2, 3, s and z; before: `wt/base10` at
  `3a7f03d`, `int`'s raw operator; after: `unchecked_*` where the overflow obligation holds; one build per opt-level,
  deterministic, so no statistic). Of 15 `int` probes (`+`, `-`, `*` on `i32`, `u64`, `u32` with a hole, `u16`, a
  `checked_add`, a fold, comparisons of a result with an operand), 14 are identical at every opt-level, as LLVM already
  infers the no-wrap facts from the hull reads assume (U1); `(lhs + rhs) > lhs` on `-1000..=1000` becomes `rhs > 0` at
  opt-level 1 only (14 to 13 instructions). The `STORAGE` case pins it: `int proven sum` matches hand-written
  `unchecked_add` at opt-levels 1, 2, 3, s and z, and `STORAGE_NO_WRAP_OPERATIONS` differs from the same code with
  `wrapping_add` at opt-level 1.
- **Miri** (`test_miri.rs`, `cargo miri test --release`): the forms on valid values in a release build, every `u8`/`i8`
  value of each niche encoding (`MIRI_NICHE_STORAGE`) and of pattern storage (`MIRI_PATTERN_STORAGE`), a `sequential`
  sum of values stored through a `pub` field reaching the checked arithmetic, not U3 (`MIRI_VISIBLE_FIELD`), and a value
  transmuted outside the assumed hull reported as undefined behavior.
- **The emitted operators** (`test_proof_sweep.rs`): every operator of `u8`/`i8` wrappers under `int`, `wrapping`,
  `sequential`, `circular`, `delta` and `saturating`, over every operand pair, in a release build with debug assertions
  on, so `_proven`'s and U3's `debug_assert!` see every result a proof lets through.
- The e2e suite runs under the default `allow`; tests that transmute pin `unsafe_code = deny`.

## Rejected alternatives

- **`deny` by default (generated `unsafe` as an opt-in).** Decided first (2026-11-28) and replaced on 2026-11-29: the
  safe `match` that builds enum storage compiles to a jump or lookup table where the input comes from a narrower type
  (ADR 0012), so enum storage, which gives LLVM the domain at no cost, needs U5 to be free, and the user chose to have
  it on by default. `deny` keeps the safe output for whoever needs it.
- **A third level, `local`, as the default** (U5 and U7 only; U1, U2, U3 and U6 under an explicit `allow`). Introduced
  and removed on 2026-12-11: it hedged against unverified analyses, so that a bug in one would store an invalid value
  instead of reaching undefined behavior. Verifying the analyses once, as a compiler is tested rather than rechecked per
  program, removed its reason; a level needs a workload the others cannot express.
- **Checking each proof again at expansion** with a second, simpler checker before using it. Rejected for the same
  reason: the prover is a fixed function, so it is verified once in typekin's tests, not in every consumer's build.
- **`unsafe` beside debug-only validation** (the `lax` level ADR 0009 rejects). Its validation would run only with debug
  assertions, so the fact every form assumes would not hold in release.
- **U4, `assert_unchecked(lhs.checked_op(rhs).is_some())` before `/` and `%`**, where a proof showed the divisor ≠ 0
  and, beside `MIN`, ≠ -1, removing rustc's class-A tests from a checked division. Implemented first and removed with
  `strict` (`c4e62dc`, ADR 0009): no configuration divides under checked arithmetic (`sequential` and `counter` have no
  `/`), and where the domain excludes 0, U1's hull already lets LLVM drop the zero test of a plain division. The
  numbering keeps its gap.
- **Assuming callback results** (`assert_unchecked(valid(raw))`). An assumed call may stay in the code, and a callback
  is opaque to typekin's proofs.
- **Hiding generated `unsafe` from the `unsafe_code` lint** (spans of the macro's own, as before 2026-12-11). A crate
  that forbids `unsafe` code compiled with typekin's `unsafe` inside it, unseen. Also rejected: a key choosing between
  hidden and exposed spans. A Cargo feature that forces `deny` across the dependency graph, rejected because Cargo
  unifies features (the reason ADR 0010 removed the ones that changed output): any crate in the graph could impose it on
  the whole build. Briefly accepted on 2026-12-17 as a `no_unsafe` kill switch and reverted the same day for that
  reason; the switch is the `TYPEKIN_NO_UNSAFE` environment variable, set only by whoever builds.
- **Reading `TYPEKIN_NO_UNSAFE` during expansion.** A proc macro's `std::env::var` is untracked on stable
  (`proc_macro::tracked_env` is nightly-only), so changing the variable would leave stale expanded artifacts. The
  `build.rs` of `typekin-macros` tracks it instead.
- **`RUSTFLAGS --cfg` as the switch.** Under `--target`, `RUSTFLAGS` does not reach proc macros, which are built for the
  host.
- **`packed` accepting the key as a no-op.** Implemented first (a deliberate exception to the targeted-diagnostic rule)
  and replaced by a rejection (`42b03b9`): a packed record generates no `unsafe`, and a key that is silently ignored
  contradicts "unsupported attributes produce a targeted diagnostic".
- **An `unsafe trait` as U8's promise** (`unsafe impl IntKin`, and `unsafe impl Vouched` before it). Two `unsafe` sites
  per type (the impl and the data it vouches for), and a `deny` type could publish no unvouched data through the same
  trait. The safe trait with the `unsafe` builder `vouched()` keeps one site and the unvouched path (ADR 0026).
- **No `AsRef<raw>` on `NonZero` storage at all.** The borrow needs `unsafe` before 1.101; under `allow` U7 provides it,
  and it becomes safe code once `rust-version` allows.
- **U6 behind the crate's `nightly` Cargo feature.** The feature is gone (ADR 0010); pattern storage is an explicit
  per-type choice that needs `with = nightly`, and the declaring crate adds `#![feature(pattern_types)]`.
- **A typekin Cargo feature for the `unsafe_code` default.** Cargo unifies features across the graph, so one crate
  enabling it would change every other crate's types: narrow storage would lose its enum and with it the `Option` size,
  `storage = pattern` and `AsRef<raw>` on `NonZero` storage would become errors, and vouching would turn off. The
  declaring crate's own `[lints]` table decides for its types alone. The `TYPEKIN_NO_UNSAFE` kill switch is a different
  thing, not a default: it only removes `unsafe`, and only whoever builds sets it, at a cost that project chooses for
  its whole build.
- **A global default only per type** (`allow` unless each type says `deny`). Superseded on 2026-12-17: a crate that
  forbids `unsafe` code had to repeat the key on every type; its manifest now sets the default.

## Consequences

- An unsound proof or a wrong storage hull is undefined behavior under the default: the prover verification of
  `t_domain_prover` and the exhaustive `u8`/`i8` soundness tests (ADR 0005) must keep passing, and so must the Miri
  tests.
- ADR 0026's rule that a wrong `Within` proof cannot become undefined behavior holds only under `unsafe_code = deny`.
- User `unsafe` that builds a value outside the domain (FFI, `transmute`, `bytemuck`) is undefined behavior under the
  default, not merely an invalid value. The crate documentation states the default, the catch, and what `deny` restores.
- A crate that forbids `unsafe` code in its manifest gets the safe output by default; one that forbids it only in the
  crate root sees typekin's `unsafe` at each type's name and opts out with the manifest table or `unsafe_code = deny`.
- A build with `TYPEKIN_NO_UNSAFE=1` has no generated `unsafe` in any typekin type, at `deny`'s cost for every crate in
  it; a dependency's `storage = pattern` or `with = as_ref` on `NonZero` storage fails its build there; any other set
  value fails the build.
- The forms change no signature: what LLVM folds is never visible in the API.
