# ADR 0015: Sequence numbers, points and offsets, generic markers

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-10)
- Related: `typekin-macros/src/integral/items.rs` (`make_precedes`), `typekin-macros/src/integral/profile.rs`
  (`circular`, `delta`, `point` rows of `PROFILES`), `typekin-macros/src/integral/maker.rs` (`phantom_for`,
  `const_marker`), `typekin-macros/examples/my_tcp.rs`, `typekin-macros/examples/my_sequence.rs`,
  `typekin-macros/src/ztests/e2e/test_integral_generic.rs`; ADR 0010, ADR 0012, ADR 0014, ADR 0019, ADR 0020, ADR 0024,
  ADR 0038

## Context

The requirements come from Noah Kawaguchi's article "Encoding TCP in Rust's Type System, Part 1: A Sequence Number Is
Not a u32" (2026-10-17, <https://noahkawaguchi.com/blog/typenet-post-1/>, on
[Typenet](https://github.com/noahkawaguchi/typenet)). It builds up TCP sequence numbers in stages. A comparison of the
article with typekin found: "Typekin starts by giving wrappers integer-like behavior; the article progressively removes
integer behavior and replaces it with a specific algebra." Measured gaps at the time:

- generated `+`/`-` did not wrap TCP-style;
- `Point - Point -> Offset` had to be written by hand;
- generic `In`/`Out` markers were impossible;
- `Seq(Wrapping<u32>)` was rejected.

## Decision

### Serial comparison

Circular wrappers have no `PartialOrd`/`Ord` (ADR 0014). `circular` generates `precedes`, which uses the strict
half-range rule: equal and antipodal values return `false`. `delta` is `circular` without `precedes`; which one a type
is decides it, with no key of its own.

``` rust
pub const fn precedes(self, that: Self) -> bool {
    let lhs = self.raw() as u32; // the raw type's unsigned counterpart
    let rhs = that.raw() as u32;
    let difference = rhs.wrapping_sub(lhs);
    let half = (1 as u32) << (u32::BITS - 1);
    return difference != 0 && difference < half;
}
```

It is `const` by the `Value` constness group (ADR 0010), and it stays generated under `with = rt` (ADR 0038).

### Points and offsets

- Positions (`point`: no point + point, point − point allowed, composable as `[circular, point]`) are separate from
  relative changes (`delta`). Offsets may be signed or unsigned.
- `point - point` is generated, its output an offset through `produce`. `point ± offset` has an output of its own (the
  point), so it is the caller's hand-written impl beside the generated operators (ADR 0020):

``` rust
#[typekin::integral(
    profile = [circular, point],
    tree = Direction { In, Out },
    produce = Self::into_offset(_) -> SeqOffset<D>,
)]
struct SeqPoint<D: Direction>(u32);

#[typekin::delta]
struct SeqOffset<D: Direction>(i32);

// `impl Add<SeqOffset<D>> for SeqPoint<D>` and `Sub` are written by hand, through `make` (ADR 0020).
```

- `examples/my_tcp.rs` and `examples/my_sequence.rs` both declare their sequence point `profile = [circular, point]`:
  `circular` gives the wrapping arithmetic and `precedes`, `point` removes `point + point` and `Neg` (ADR 0014).

### Generic markers

- One generic declaration (`SeqPoint<D: Direction>(u32)`, `SeqOffset<D>(i32)`) replaces four concrete types. Typekin
  appends one private `PhantomData` field per parameter, in declaration order: `PhantomData<T>` for types,
  `PhantomData<&'a ()>` for lifetimes, and for a const parameter a private `#[doc(hidden)]` marker type
  (`__Typekin{Type}Const{index}<const VALUE: T>`, with fresh names that avoid the user's) wrapped in `PhantomData`.
  There is no macro option for these fields.
- The value field is one concrete primitive integer (or float), and it must be private in generic declarations.
- Generated `Copy` and `Clone` impose no bounds on the markers; generic wrappers compare through their own `Rel` impls
  rather than a derive, which would bound the parameters (ADR 0019).

## Rejected alternatives

- **`PartialOrd`/`Ord` for wrap-around comparison.** It "violates both the transitivity and duality (`a < b` if and only
  if `b > a`) requirements", so the article and typekin "stick with `a.precedes(b)`". Before that it was a free function
  `seq_lt`, then a `SeqCmp` trait so that the name sits between its operands.
- **A `precedes = false` key on `circular`.** Implemented first and removed (`42b03b9`): `circular` with
  `precedes = false` is `delta`, a second spelling of the same type.
- **`SeqDist` instead of an offset.** "A distance is symmetric and non-negative, while an offset … is signed and
  directional."
- **`Wrapping<u32>` as the model or as the field.** `Wrapping<u32>` is just as much a round-robin counter. It defines
  `<`, and sequence numbers must not have that. A `Seq(Wrapping<u32>)` field is still rejected (one primitive field);
  `Wrapping` storage comes from the `wrapping` profile instead (ADR 0012, ADR 0014).
- **Offsets always signed (like a signed `Duration`).** Window sizes and payload lengths are naturally unsigned, so both
  are allowed.
- **Names for `delta`:** `offset` (picked first on the claim that an offset is signed-only, which was wrong: "My
  distinction was wrong"), `unordered` (describes an omission, not the role), `no_precedes` (exposes a generator
  switch), `circular_offset` (repeats inherited behavior). `point` is a position, `delta` a relative change.
- **A generic `minimal`/`restricted` profile instead of `point`**, to shorten the TCP `without` lists. Most entries were
  redundant with `circular`: "Remove the redundant settings; use `point` if we want to name the remaining semantic
  distinction."
- **Four concrete wrappers (`InSeqPoint`, …).** Friendship would be enough for them, but it duplicates declarations.
  "Friendship controls which *types* may interact; it cannot distinguish inbound and outbound values of the same type."
  Phantom generics separate directions.
- **One `PhantomData<(...)>` for all parameters.** Rejected so that field order mirrors declaration order.
- **`PhantomData<fn() -> T>`.** "`PhantomData<T>` is intentional: it gives … normal ownership, variance, drop-check,
  `Send`, and `Sync`. Do not substitute `PhantomData<fn() -> T>`."
- **Generic numeric field (`struct Value<T>(T)`).** The primitive, storage plan, profiles, and domains must be
  "statically resolved."
- **Public value field in generic declarations.** The appended phantom fields change the tuple constructor's arity, so
  the field is private and construction goes through `make`/`try_make`/`of`.
- **`circular` without `+` for the point** (`#[typekin::circular(without = math_add, ..)]`). Operators are the profiles'
  alone (ADR 0014), so `math_add` is no flag a caller names; `point` says what the removal meant.

## Consequences

- `Foo<In>` and `Foo<Out>` get separate friendship instantiations (ADR 0024) but share one configuration. Behavior that
  differs per marker needs concrete types.
- Typekin prevents mixing directions, but it cannot prove protocol-state facts such as `SND.UNA <= SND.NXT` or that live
  values stay within half a range. Level 4 of the article still does not catch `snd_una - snd_nxt`. The TCP example
  shows sequence arithmetic and stream separation, not a TCP transport.
