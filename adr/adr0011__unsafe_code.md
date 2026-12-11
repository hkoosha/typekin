# ADR 0011: Generated `unsafe` code (`unsafe_code`), and where UB can arise

- Status: Accepted (implemented)
- Date: 2026-11-28 (revised 2026-12-11)
- Related: `typekin-macros/src/integral/cfg.rs` (`UnsafeCode`, `WrapperWide::unsafe_code`, `Cfg::unsafe_local`,
  `Cfg::unsafe_assuming`, `Cfg::assumed_hull`, `Cfg::settle_as_ref`, `Cfg::settle_pattern_storage`),
  `typekin-macros/src/integral/maker.rs` (`StoragePlan`), `typekin-macros/src/integral/compute.rs` (`Maker::unproven`),
  `Cargo.toml` (`rust-version`), `typekin-macros/src/ztests/e2e/test_miri.rs`,
  `typekin-macros/src/ztests/e2e/test_storage_asm.rs`, `typekin-macros/src/ztests/e2e/asm_case_storage.rs`; ADR 0005,
  ADR 0006, ADR 0008, ADR 0009, ADR 0010, ADR 0012, ADR 0018, ADR 0025, ADR 0026, ADR 0039, ADR 0040

## Context

Typekin knows each wrapper's domain; rustc and LLVM do not. Closure proofs (ADR 0005) remove typekin's own checks, and
the choice of storage (ADR 0012) tells LLVM a range without `unsafe`. Some optimizations have no safe form:

- assuming the domain's hull on a read of a primitive field, at any hull size;
- removing the zero test of `NonZero` construction after validation;
- building enum storage without a `match`, which LLVM compiles to a table (ADR 0012);
- a pattern-type field (nightly);
- borrowing the raw value out of `NonZero` storage.

They differ in what their soundness rests on. Building enum storage by a range test and `transmute`, and borrowing out
of `NonZero` storage, are sound by the few lines that write them and std's documented layout. The others assume that
typekin's analyses of the domain are right: the hull, the zero probe, and the closure proofs. Those analyses are a lot
of code, tested exhaustively only on 8-bit types over chosen domains, and a mistake in them under such a form is
undefined behavior in every consumer's release build.

The places where an invalid value becomes undefined behavior must be known and documented, with and without these forms.

## Decision

### The key

- **`unsafe_code = allow | local | deny`**, a wrapper-wide root key. It mirrors rustc's `unsafe_code` lint and is no
  profile setting.
  - `local` emits only the forms whose soundness the lines that write them show: U5 and U7 (`Cfg::unsafe_local`).
  - `allow` adds the forms that assume typekin's analyses: U1, U2, U3 and U6 (`Cfg::unsafe_assuming`).
  - `deny` emits no `unsafe`: the output is fully safe.

- **`local` is the default** (`WrapperWide::unsafe_code`): as written, else `local`. It keeps what made generated
  `unsafe` worth having by default, enum storage at no cost (U5), while a bug in an analysis stores an invalid but
  defined value instead of reaching undefined behavior. `allow` costs a caller one word.

- **Where the key is taken.** Integral and its fixed-profile entry points, and the bitflag root, which forwards it to
  its value type (`WrapperWide::embed`). Every other site rejects it at the key with a targeted diagnostic: floats
  (`Cfg::check_kind_settings`; a float form waits for a measured gain, so float output never contains generated
  `unsafe`), and `text`, `packed` and bitflag's nested `integral = [..]` (`REJECTIONS`). `duration` and `bytes` have no
  such key. Both predicates hold only for integers.

  ``` text
  float types generate no `unsafe` code; remove `unsafe_code`
  a packed record generates no `unsafe` code; remove `unsafe_code`
  `text` does not support `unsafe_code`
  unsafe_code belongs on the bitflag root, not in integral = [..]
  ```

### The invariant every form rests on

- **Every use rests on a fact that holds in every build:** a validation that has run, a range test beside the form (U5),
  std's layout (U7), or a closure proof with written evidence (ADR 0005). Hence, under `allow`:
  - a `typekin` friend's value outside its published domain (possible only through user `unsafe`, ADR 0025) is undefined
    behavior in the target;
  - under the `checked` profile nothing is proven (ADR 0008), so U3 never applies there.
- **Assumed facts are pure and cheap, never callbacks.** An assumed expression that contains a call may stay in the code
  (probe: LLVM ignores `assert_unchecked(x % 3 != 0)`). U1 assumes the accepted domain's hull (ADR 0006), never a
  `valid` callback.
- **Debug builds still check.** Each form tests or `debug_assert!`s its fact first
  (`"typekin storage invariant violated"`, `"typekin proof violated"`, or the storage's own failure message), and the
  `debug_assert!` in `_proven` and `_within` stays (ADR 0005, ADR 0026).
- **Generated `unsafe` keeps typekin's spans** and carries a `// SAFETY:` comment naming the fact.

### The forms

+----------------------------------------------------+-----------------------------------+---------------------------+
| Form                                               | Where                             | Replaces                  |
+====================================================+===================================+===========================+
| U1 `assert_unchecked(hull)` on every read of the   | primitive, `NonZero`, narrow and  | nothing: tells LLVM the   |
| private field (`StoragePlan::extract`); `allow`    | niche storage, where the accepted | range at each read, as    |
|                                                    | domain has one hull at every      | enum and pattern storage  |
|                                                    | pointer width, narrower than the  | do through their type     |
|                                                    | raw type, at any size             | (those assume nothing)    |
|                                                    | (`Cfg::assumed_hull`)             |                           |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U2 `NonZero::new_unchecked`; `allow`               | `NonZero` and niche storage       | the safe constructor's    |
|                                                    | writes after validation, a proof, | zero test                 |
|                                                    | or a `Within` proof               | (`storage_expression`)    |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U3 `unchecked_add`/`sub`/`mul`; `allow`            | operations proven free of         | `wrapping_*`; adds LLVM's |
|                                                    | overflow (ADR 0005)               | no-wrap facts             |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U5 a range test, then `transmute` from the raw     | enum storage writes               | the safe `match`, which   |
| value; `local` and `allow`                         | (`__typekin_store`)               | LLVM compiles to a jump   |
|                                                    |                                   | or lookup table (ADR      |
|                                                    |                                   | 0012)                     |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U6 `transmute` into and out of a pattern type;     | pattern storage                   | the hull at any size,     |
| `allow`                                            | (`storage = pattern`, ADR 0012)   | with no read-side         |
|                                                    |                                   | assumption                |
+----------------------------------------------------+-----------------------------------+---------------------------+
| U7 a pointer cast from `&NonZero<T>` to `&T`;      | `AsRef<raw>` on `NonZero`         | the missing borrow: under |
| `local` and `allow`                                | storage, inside `Wrapping` or not | `deny` there is no        |
|                                                    | (`StoragePlan::extract_ref`)      | `AsRef<raw>` on `NonZero` |
|                                                    |                                   | storage                   |
+----------------------------------------------------+-----------------------------------+---------------------------+

- **U1** reads the field, tests the hull with `debug_assert!`, then `assert_unchecked`s it. Bitflag value types assume
  nothing on reads.
- **U2** writes `new_unchecked` of the (niche-encoded) value after a debug-build zero test that panics with the
  storage's message. Under `local` and `deny` the write is `NonZeroX::new`; ADR 0012 decides what its `None` does.
- **U3** (`Maker::unproven`) emits `debug_assert!(lhs.checked_op(rhs).is_some(), "typekin proof violated")` first. It
  covers `+`, `-` and `*`. Under `local` and `deny` a proven operation is `wrapping_*`.
- **U5** keeps the range test in every build: `__typekin_store` returns `None` outside the hull, and only the variant is
  built by `transmute`. One function (`StoragePlan::declaration`) writes the test, the `transmute` and the enum's
  variants from the same `(lo, hi)`. Under `deny` the store is a `match`.
- **U6** writes test the hull only in debug builds and panic with the storage's message; reads `transmute` back, which
  is always sound since every value of a pattern type is a value of its raw type. Both are valid in `const fn`. LLVM
  learns the range from the type at every load and parameter, so reads assume nothing. Pattern storage under `local` or
  `deny` is an error (`` pattern storage needs `unsafe_code = allow` ``).
- **U7** borrows the `NonZero` (out of `Wrapping` by field access) and casts the reference to `&T`: sound because
  `NonZero<T>` and `Wrapping<T>` are `#[repr(transparent)]` with documented same-layout guarantees, and every
  `NonZero<T>` value is a valid `T`. A `debug_assert!` compares the borrow with `get()`.
  - Under `deny`, `AsRef` is off by default on `NonZero` storage, and an explicit `with = as_ref` is an error
    (`Cfg::settle_as_ref`):

    ``` text
    as_ref cannot borrow the raw value of NonZero storage under `unsafe_code = deny`; use `unsafe_code = local` to
    borrow it by a pointer cast, or `without = non_zero` to store the primitive
    ```

  - **U7 is temporary.** `impl From<&NonZero<T>> for &T` (`more_from_nonzero`) is stable in 1.101 (`since = "1.101.0"`
    in nightly 1.102's `core`). Once `rust-version` (1.97) reaches 1.101, the borrow becomes that conversion, U7 is
    retired, and `deny` gets `AsRef<raw>` too. The emitter says so beside the cast, and the generated `as_ref` carries
    the same note as a doc line (`StoragePlan::borrow_doc`).
- **`unsafe` core methods are never forwarded** as API (ADR 0018), even where typekin uses them internally.

### What `local` and `deny` restore

Both: `NonZeroX::new` and `get()`, `wrapping_*` and rustc's own division checks, no pattern storage (it is an error),
and no assumption on reads. `deny` also builds enum storage by `match` (opt-in there, ADR 0012) and has no `AsRef<raw>`
on `NonZero` storage.

### Where UB can arise

+----------------------------+-----------------------------------+----------------------------------------------------+
| Source of an invalid value | `unsafe_code = allow`             | `unsafe_code = local` (default) and `deny`         |
+============================+===================================+====================================================+
| A wrong proof: closure,    | UB in release; debug builds panic | release stores the invalid value silently; a write |
| `Within`, `Rescale`,       | first at the form's or            | that `NonZero`, niche or enum storage cannot hold  |
| saturation, or one that    | `_proven`'s/`_within`'s           | panics (`zero cannot be stored`,                   |
| removed a check (an        | `debug_assert!`                   | `value outside the stored range`)                  |
| analyzer bug)              |                                   |                                                    |
+----------------------------+-----------------------------------+----------------------------------------------------+
| A `typekin` friend's value | UB, at construction (U2, U5, U6)  | trusted (ADR 0025): the target may store an        |
| outside its published      | or at the first read (U1)         | invalid value; a write the storage cannot hold     |
| domain (only through user  |                                   | still panics                                       |
| `unsafe`), taken through a |                                   |                                                    |
| domain-aware friendship    |                                   |                                                    |
+----------------------------+-----------------------------------+----------------------------------------------------+
| User `unsafe`              | UB for any value outside the      | primitive and narrow storage: an invalid but       |
| (`transmute`, FFI,         | assumed hull, at the first read   | defined value. `NonZero` and niche storage: a      |
| `bytemuck`) of an invalid  | (U1), and for any value the       | stored 0 is UB (Rust's validity invariant). Enum   |
| raw value                  | storage type cannot hold          | storage (automatic under `local`): any value       |
|                            |                                   | outside the hull is UB                             |
+----------------------------+-----------------------------------+----------------------------------------------------+

Under `local` and `deny`, every typekin write of `NonZero` storage goes through `NonZeroX::new`, refused or panicking
(ADR 0012), and every write of enum storage through its range test, so a stored value outside them is UB only through
user `unsafe`.

### What answers the objections to `assert_unchecked`

ADR 0005 rejects `assert_unchecked(valid(raw))` on every read for three reasons: `unsafe` on every access, possible
pessimization of unrelated code, and correctness invisible to tests. U1 differs (the hull, a pure fact, never a
callback), and each objection is answered: U1 is opt-in (`allow`); the assembly suite compares every form against
hand-written code and requires the `unsafe` forms never to be longer than the `deny` output (ADR 0040); Miri runs over
the forms (ADR 0039); and `local` and `deny` assume nothing on reads.

### `#![forbid(unsafe_code)]` in the consumer

rustc's `unsafe_code` lint skips what an external macro's own spans cover, so `unsafe` written at the macro's spans
passes `#![forbid(unsafe_code)]` unseen. Typekin writes every generated `unsafe` block's keyword and braces at the
annotated type's name (`zz_lib::unsafe_block`; a bitflag's at the enum's name), so the lint reports it there, once per
type, and a consumer that forbids or denies `unsafe` code sets `unsafe_code = deny` on that type. Typekin emits no
`allow(unsafe_code)`, which `forbid` would itself reject. Decided 2026-12-11; there is no key or feature for it.
Fixture cases: `FORBIDDEN_DEFAULT_UNSAFE`, `FORBIDDEN_ALLOWED_UNSAFE`, `FORBIDDEN_BITFLAG_UNSAFE` (rejected), and
`FORBIDDEN_UNSAFE_CONSUMER` (compiles with `unsafe_code = deny`).

## Evidence

- **Assembly** (ADR 0040, the `STORAGE` case, rustc nightly, x86-64): U1 and U5 with enum storage, an index without a
  bounds check, a divisor without a zero test and a validation that folds, each identical to hand-written code at
  opt-levels 1, 2, 3, s and z; `unsafe_code = deny` controls keep their checks; the `unsafe` forms (the default `local`
  and `allow`) are never longer than the `deny` output. U6 and niche storage results are in ADR 0012.
- **Why U5 exists** (`STORAGE_MATCH_OPERATIONS`, rustc 1.102.0-nightly 2026-12-10, x86-64): enum storage over `1..=200`
  on a `u32`, built from a `u8`, equals a hand-written range test under the default, and keeps a lookup-table load under
  `deny`'s `match`, at opt-levels 1, 2, 3, s and z. The table depends on the hull: `..=255` on a `u16` from a `u8` keeps
  one too, while `..=100` on a `u32` from a `u8` folds both ways. When the pair matches, U5 buys nothing and can go.
- **U3 tokens**: `t_proof` (unchecked under `allow`, `wrapping_*` under the default). **Diagnostics and level tokens**:
  `t_integral` (and the float, text, bitflag and packed rejections).
- **Miri** (`test_miri.rs`, `cargo miri test --release`): the forms on valid values in a release build, U5 and U7 under
  the default, every `u8`/`i8` value of each niche encoding (`MIRI_NICHE_STORAGE`) and of pattern storage
  (`MIRI_PATTERN_STORAGE`) under `allow`, and a value transmuted outside the assumed hull reported as undefined
  behavior.
- The e2e suite runs under the default `local`; tests of U1, U2, U3 and U6 pin `unsafe_code = allow`, and tests that
  transmute pin `unsafe_code = deny`.

## Rejected alternatives

- **`deny` by default (generated `unsafe` as an opt-in).** Decided first (2026-11-28) and replaced on 2026-11-29: the
  safe `match` that builds enum storage compiles to a jump or lookup table where the input comes from a narrower type
  (ADR 0012), so enum storage, which gives LLVM the domain at no cost, needs U5 to be free, and the user chose to have
  it on by default. `deny` keeps the safe output for whoever needs it.
- **`allow` by default, with two levels.** The default from 2026-11-29 to 2026-12-11. Its reason was enum storage, which
  `local` keeps; the forms it added by default make a bug in any of typekin's analyses undefined behavior in every
  consumer's release build, which tests can make unlikely but not impossible. Deciding the default after more soundness
  sweeps was considered: a clean sweep shows the analyses right on the domains it tries, not on all of them, so it could
  not have justified `allow`.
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
  hidden and exposed spans, and a Cargo feature that forces `deny` across the dependency graph (Cargo unifies features,
  the reason ADR 0010 removed the ones that changed output).
- **`packed` accepting the key as a no-op.** Implemented first (a deliberate exception to the targeted-diagnostic rule)
  and replaced by a rejection (`42b03b9`): a packed record generates no `unsafe`, and a key that is silently ignored
  contradicts "unsupported attributes produce a targeted diagnostic".
- **No `AsRef<raw>` on `NonZero` storage at all.** The borrow needs `unsafe` before 1.101; under `local` and `allow` U7
  provides it, and it becomes safe code once `rust-version` allows.
- **U6 behind the crate's `nightly` Cargo feature.** The feature is gone (ADR 0010); pattern storage is an explicit
  per-type choice that needs `with = nightly` and `unsafe_code = allow`, and the declaring crate adds
  `#![feature(pattern_types)]`.

## Consequences

- An unsound proof or a wrong storage hull is undefined behavior under `allow` and an invalid value (or a panic at a
  storage write) under the default: closure proofs stay sound over-approximations with exhaustive `u8`/`i8` soundness
  tests (ADR 0005), and the Miri tests must keep passing.
- ADR 0026's rule that a wrong `Within` proof cannot become undefined behavior holds under `local` and `deny`.
- User `unsafe` that builds a value outside the domain (FFI, `transmute`, `bytemuck`) is undefined behavior under
  `allow`, and under the default where the storage cannot hold it (enum storage outside its hull, a stored 0 in
  `NonZero` or niche storage); otherwise it is an invalid value. The crate documentation states the default, the catch,
  and what `allow` adds and `deny` removes.
- Code that relied on U1 to U3 by default (a divisor's zero test removed through the hull, unchecked proven arithmetic)
  writes `unsafe_code = allow`; pattern storage needs it too.
- The forms change no signature: what LLVM folds is never visible in the API.
