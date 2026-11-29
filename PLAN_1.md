# PLAN_1: future work

- §1: error messages with your own wording
- §2: the second domain (`refine`).
- §3: what the check-levels plan left: deferred storage forms and its future
  work.

## 1. Error messages with your own wording

The idea of `master@23254e2:PLAN_4.md` (a per-type noun, the domain as data, no
hand-written Serde impls for a better message) is designed in `PLAN_2.md` G3,
with the message format every generated message follows (static part first,
context appended) and the amendment of ADR 0035 it needs; G4 extends it to text
callbacks that say why. Nothing here is implemented.

## 2. The accepted domain (`refine`)

Moved from `master@23254e2:PLAN_1.md` (§3.8, L28, L30, Q38, and its reserved ADR
0041, never written) on 2026-11-28 (Q44). Its reason there was to let a consumer
optimize before a signature changes at `total`. Under that plan's L44 and ADR
0028 no signature depends on a proof: at `panic_at = anything` every regular
form returns `T`, and below it nothing is proven. Narrowing `domain` itself
already gives the optimization. What a second domain would still add: validation
and storage follow a narrower domain while what dependents see stays the wider
one.

### 2.1 Design (2026-11-08, adjusted 2026-11-28)

A type would have two domains: the API domain, written `domain`, and the
accepted domain, written `refine`.

| Domain          | Decides                                                                                                                                                                                                          |
|-----------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| API domain      | what other types see: the published `Within` form and 8-bit table (Q38), the "Cannot fail validation" doc lines, what `prove = [...]` is checked against                                                        |
| accepted domain | validation and optimization: every ingress (`try_make`, `of`, parsing, Serde, literal macros), result validation, which runtime checks proofs remove, enum storage's hull, `NonZero` inference, U1's assumptions |

- **Subset rule.** `refine` must be a subset of `domain`, equal or proper.
  Expansion checks it at every pointer width with the `Form` subset check
  (`zz_domain_within::subset`, as `primitive_verdict` in
  `src/integral_within.rs` uses it) and fails with a counterexample otherwise.
  Without `refine` the two are equal, which is today's single `domain`.
- **Callbacks.** `valid` callbacks belong to `domain`, where they block proofs
  as today. A value must pass them in both domains.
- **The catch, documented as the consumer's decision.** Values the API domain
  admits but the accepted domain rejects are no longer accepted: `try_make`
  returns `Err` for them, `of` panics, and deserializing them fails.
- **Storage is layout.** `NonZero` inference (and enum storage) follow the
  accepted domain, so narrowing it can change `size_of::<Option<W>>()`.

Worked example: `struct Pct(u8)` with `domain = ..=100`, at
`panic_at = anything`:

| `refine`        | `a \| b`                              | `a & b`                                            |
|-----------------|---------------------------------------|----------------------------------------------------|
| none (`..=100`) | `Pct`, validated: results reach `127` | `Pct`, `_proven`: at most `min(a, b)`              |
| `..=63`         | `Pct`, `_proven`: closed over `..=63` | `Pct`, `_proven`                                   |
| `1..=100`       | `Pct`, validated                      | `Pct`, validated: `1 & 2 = 0` is outside `1..=100` |

### 2.2 Open question

- **Q38. Which domain other types see.** Options:
  - the API domain (recommended). It is a sound over-approximation of every
    value the type holds, and narrowing the accepted domain never changes what
    dependents compile against;
  - the accepted domain. Dependents prove more, but a source's narrowing or
    widening changes their proofs.

### 2.3 Work, when taken up

1. Parse `refine` beside `domain` (`ValidationCfg::parse_attr`, `src/zz_lib.rs`)
   and resolve both (`ValidationCfg::resolve`).
2. Check at expansion that `refine` is a subset of `domain` at every pointer
   width; fail with a counterexample otherwise, or with a targeted diagnostic
   where the forms cannot decide it.
3. Route validation, proofs and storage choice through the accepted domain, and
   the published `Within` constants, doc lines and `prove` through the API
   domain (per Q38).
4. Tests: `src/unit` for the subset diagnostic, equal domains accepted, and
   `valid` beside `refine`; e2e for the catch (a value in `domain` but not in
   `refine` is rejected by `try_make`) and for a dependent's `Within` proof that
   keeps compiling after a narrowing.
5. Docs: the catch of narrowing, in `src/lib.rs` (README only if asked); an
   example with its expansion.
6. A new ADR for the two domains, and ADR 0006 (domain language) for `refine`
   and its subset check.
7. Later: const-callable `valid` callbacks in `refine`, if rustc can evaluate
   them to prove the subset.

## 3. Left from the check-levels plan

`master@23254e2:PLAN_1.md` (check levels, operation forms, removing checks) was
implemented in full and dropped on 2026-11-29. These items were outside its
phases or were deferred by its answers.

### 3.1 Deferred forms

- **U6, pattern-type storage** (Q27: "U6 later"; ADR 0039). Storage whose type
  carries the domain as a pattern type, so that rustc and LLVM know it at any
  hull size where enum storage stops at 4 096 values. Pattern types are an
  incomplete internal rustc feature, so it needs an explicit nightly opt-in; the
  crate's `nightly` Cargo feature it was meant to sit behind is gone (ADR 0015,
  2026-11-29). Needs `unsafe_code = allow`, a `debug_assert!` of its fact as
  U1-U5 have, and an assembly case against U1's `assert_unchecked`.
- **Niche storage (ADR 0034, settling Q22).** Accepted, not implemented: an
  opt-in storage (working name `with = niche_storage`) for a domain that
  includes 0 and excludes some value at every pointer width; it maps one
  excluded value onto 0 (for example, swaps an excluded `MAX` with 0) and stores
  the result in `NonZero*`, so that `Option<W>` gets a niche. ADR 0011 and ADR
  0038 reserve its place in the storage precedence (enum, `NonZero`, niche,
  `Wrapping`); `StoragePlan` would gain it as another `Base` arm. Bitflag value
  types would take it only through `with = niche_storage` in their nested
  `integral = [..]`, as they take enum storage.

### 3.2 Future work named by that plan (§13)

- **Friends' domains below `panic_at = anything`.** How `of` could learn and
  check the domain of a friend that is neither a typekin type nor a primitive,
  so that such a friend keeps `of` below `panic_at = anything` too (today `of`
  over such friends becomes `try_of`; `Within` friends keep `of`).
- **`refine`**: §2. (That plan's §13 also named Serde messages; ADR 0035 has
  since moved Serde to the literal messages, and `PLAN_2.md` G3 appends the
  value.)
