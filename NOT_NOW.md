### G2. `Within` declared on the source side (cross-crate proofs)

**Today.** `friend = _(Source) -> Within` and
`friend = typekin _(Source) -> Make` are declared on the target. When the target
lives in an upstream crate and the source in a downstream crate, the target
cannot name the source.

**Consequence.** Consumers write `Target::try_make(source.raw())` plus an error
path that can never be taken, with comments like "both ranges lie inside the
target's, so this cannot fail".

```rust
// upstream crate
#[typekin::limit(domain = 1..=65_536)]
pub struct QueueCapacity(usize);

// downstream crate: today
#[typekin::limit(domain = 1..=1024)]
pub struct ServerCapacity(usize);
let capacity = QueueCapacity::try_make(server.raw()).expect("1..=1024 ⊂ 1..=65_536");
```

**Needed.** A source-side declaration that proves, at compile time, that every
value of `Self` lies in the target's published domain. It then emits an
infallible conversion that needs no validation. Proposed syntax:

```rust
#[typekin::limit(domain = 1..=1024, within = [upstream::QueueCapacity])]
pub struct ServerCapacity(usize);

let capacity: QueueCapacity = server.into();   // or ServerCapacity::into_queue_capacity
```

- Reuse the existing proof machinery: the hidden versioned `Within` constants
  the target already publishes, and `zz_domain_within`. A failed proof is a
  compile error that names a counterexample, exactly as target-side `Within`
  does.
- Rust's orphan rule allows `impl From<Local> for Foreign`, so emitting
  `From<Self> for Target` from the source crate works.
- The target must be a typekin integral wrapper that publishes its domain. `lax`
  targets, `without = within_source` targets and primitive targets are errors
  with a targeted diagnostic.
- Construct through the target's `_within` path, so it costs exactly what
  target-side `Within` costs.
- Decide in the ADR whether a `typekin`-style partial variant also makes sense:
  validate only the checks that are not implied, and panic otherwise.

**Acceptance.** A two-crate fixture: the upstream target, plus a downstream
source with `within = [..]`.

- When the source's domain fits inside the target's, the conversion compiles and
  the target's validation is absent (verified by an assembly or absence test).
- A source domain that is too wide fails to compile with a counterexample.

