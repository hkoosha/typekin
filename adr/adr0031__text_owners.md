# ADR 0031: Text owners

- Status: Accepted (implemented); the 2026-12-17 revision (the owner published in the `TextDomain`): Accepted (not yet
  implemented)
- Date: 2026-12-02 (revised 2026-12-12; 2026-12-17: the owner tag published in the `TextDomain` through `TextKin`)
- Related: `typekin-macros/src/text/owner.rs` (`TextOwner`, `OwnerRow`, `allows`), `typekin-macros/src/text/maker.rs`
  (`TextMaker::check_owner`, `make_owner_into`, `typekin_owner_checks`), `typekin-macros/examples/my_text.rs`,
  `typekin-macros/src/ztests/e2e/test_text_owners.rs`, `typekin-macros/src/ztests/e2e/fx_text_owners.rs`; ADR 0010, ADR
  0018, ADR 0022, ADR 0024, ADR 0025, ADR 0030, ADR 0033, ADR 0034, ADR 0037, ADR 0038, ADR 0041

## Context

A text that only wraps a `String` pays for a mutable buffer even when it is read once and never edited; a text shared
between owners clones its bytes; and a text fixed in the source (a tag, a protocol name) cannot be a constant, since a
`String` cannot be built in one on stable.

## Decision

### Four owners, one row each

- One macro, four owners, chosen by the field type written unqualified: `String`, `Box<str>`, `Arc<str>` (in scope from
  `std::sync` or `alloc::sync`), and `&'static str`. Any other field type is the shape error, which names the four
  ("expected a tuple struct with exactly one String, Box`<str>`{=html}, Arc`<str>`{=html}, or &'static str field").
- `TextOwner` is decided once at the parse boundary, and every capability that differs is a field of its row
  (`OwnerRow`) or a method of it; emitters never match on the field type. Generated code names `Box` and `Arc` through
  `::std` or `::alloc` as the `std` key says (ADR 0030).

### Capabilities

+---------------------------------------------------------------+----------+------------+------------+----------------+
|                                                               | `String` | `Box<str>` | `Arc<str>` | `&'static str` |
+===============================================================+==========+============+============+================+
| `try_make(owner)`, `into_inner`, `raw()`, reads,              | yes      | yes        | yes        | yes, and       |
| `Deref<str>`, `AsRef<str>`, `Borrow<str>`, `Display`,         |          |            |            | `Copy`         |
| `Debug`, `Eq`, `Ord`, `Hash`, `Clone`, `Serialize`, friends,  |          |            |            |                |
| literal macro                                                 |          |            |            |                |
+---------------------------------------------------------------+----------+------------+------------+----------------+
| `capacity`, `into_bytes`, `map`, `+`, checked edits           | yes      | no         | no         | no             |
+---------------------------------------------------------------+----------+------------+------------+----------------+
| `try_from_str`, `FromStr`, `TryFrom<&str>`,                   | yes      | yes        | yes        | no             |
| `TryFrom<String>`, `From<&str>` (unvalidated), `Deserialize`  |          |            |            |                |
+---------------------------------------------------------------+----------+------------+------------+----------------+
| `Default` from a consumed derive                              | yes      | yes        | yes        | yes            |
+---------------------------------------------------------------+----------+------------+------------+----------------+
| `EMPTY`                                                       | yes      | no         | no         | yes            |
+---------------------------------------------------------------+----------+------------+------------+----------------+

- `raw()` lends `&str` for the owned three and gives the `&'static str` by value for the borrowed one (ADR 0018).
- An `Arc<str>` clone shares the allocation. A `Box<str>` or `Arc<str>` `Default` allocates, so it has no `EMPTY`.
- What an owner cannot have is off by default, and an explicit `with` of it is an error at the flag naming the owner:
  `with = from_str` on `&'static str` fails with "`&'static str` text cannot implement `FromStr`: the input does not
  live for `'static`". The methods are generated as far as the owner has them, with no flag per method (ADR 0022).
- **`FromStr`** (flag `from_str`, on): `try_make`'s validation of the `&str`, then the owner built from it, with
  `try_make`'s error.
- **`TryFrom<&str>` and `TryFrom<String>`**: `try_make`'s validation of the text, then the owner built from the `&str`,
  or converted from the `String` (moved for a `String` text), with `FromStr`'s error; they follow the owner, not the
  `from_str` flag. Where the unvalidated `From` of the same input exists, core's blanket `TryFrom` stands instead (ADR
  0030).
- **Serde**: `Serialize` writes `str` for every owner; `Deserialize` reads the text as a borrowed `&str` or a `String`,
  validates it, and only then copies or converts it into the owner (ADR 0030), so a `&'static str` text gets `Serialize`
  only (ADR 0037).

### Constness

`konst` (ADR 0010) makes `const` only what the owner can (`TextOwner::allows`): reads need a `const` read of the owner,
and what takes the owner by value needs a `const` destructor, which a `Box<str>` or `Arc<str>` does not have even on
nightly, and a `String` has only on nightly (`const_destruct`). A `&'static str` has nothing to drop, so its ingress is
`const` on stable.

+---------------------------------------------------------------+-----------+------------+------------+----------------+
| Items                                                         | `String`  | `Box<str>` | `Arc<str>` | `&'static str` |
+===============================================================+===========+============+============+================+
| reads (`as_str`, `as_bytes`, `len`, `is_empty`, `raw()`;      | `stable`  | `stable`   | never      | `stable`       |
| `String`'s `capacity`)                                        |           |            |            |                |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| `try_make`, `is_valid`, `into_inner`                          | `nightly` | never      | never      | `stable`       |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| the error's `message()`, which reads nothing of the owner     | `stable`  | `stable`   | `stable`   | `stable`       |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| `From<Owner>` of an unvalidated text                          | `nightly` | `nightly`  | `nightly`  | `nightly`      |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| `into_bytes` (`String` only), friendship (`of`, `try_of`,     | `nightly` | never      | never      | `nightly`      |
| `TextMake`)                                                   |           |            |            |                |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| `Default`                                                     | `nightly` | never      | never      | `nightly`      |
+---------------------------------------------------------------+-----------+------------+------------+----------------+
| the literal macro's constructor (ADR 0034)                    | never     | never      | never      | as `try_make`  |
+---------------------------------------------------------------+-----------+------------+------------+----------------+

- `stable` here means `konst = stable` (the default) and `nightly`, and `konst = read` as far as ADR 0010 allows: under
  `read`, `try_make` and `is_valid` lose `const` beside `valid` callbacks or `parsed`, while the reads, `into_inner`,
  and `message()` keep it.

- So a `&'static str` text's `is_valid`, `try_make`, `into_inner`, `message()`, and literal constructor are `const` on
  stable, and its literal macro yields a constant (ADR 0034):

  ``` rust
  #[typekin::text(domain = {"draft", "published"})]
  pub struct MyStage(&'static str);

  pub const DRAFT: MyStage = my_stage!("draft");
  ```

- A `const` literal `domain` check compares with the byte loop `same` (`str`'s `==` is not `const` on stable).

- Typekin never drops `const` because of what validation calls: a non-`const` `valid` callback on a `&'static str` text
  is rustc's error, answered with `konst = read` or `none`. `parsed` calls `FromStr`, never `const`, so beside a `const`
  `try_make` it is an error at its type: "`parsed` calls `FromStr`, which is not const, and a `&'static str` text's
  `try_make` is const under `konst = stable`; write `konst = read`" (ADR 0033).

### Friends

- A callback `Make` friend returns the target's owner (`fn headline_tag(Headline) -> &'static str`).
- A `typekin` friend (ADR 0025) takes the source's `into_inner()` and converts it to the target's owner through a
  private trait the target declares in its scope, `TextOwnerInto`, with one impl per owner: the same owner moves
  (`const` with the friendship), owned to owned and `&'static str` to owned convert with `From`, and `Arc<str>` copies
  through `&str`.
- An owned source cannot become a `&'static str`. The source's owner is unknown at expansion, so every text publishes
  its owner tag in its domain (`<Source as ::typekin::proof::TextKin>::DOMAIN.owner()`, a `TextOwner` tag defined in
  `typekin-proof`; until 2026-12-17 the constant `TEXT_OWNER: u8`, whose indices the `text` macro documented), and a
  `&'static str` target checks it in a `const _` item that `cargo check` evaluates:
  `` Label: cannot borrow a `String` source for `'static`: Draft ``. The `TextOwnerInto` impl for an owned source panics
  (`typekin text owner invariant violated`), which the check makes unreachable.

### Facet

In the facet modes (the default and `konst = nightly`, ADR 0041) every owner implements the facet crate's `Typekin` and
`Text`; a `String` text also `TextString` and `TextEdit` (ADR 0038). Under `without = external` they are inherent.
`const impl` of them follows the table's friendship row.

## Rejected alternatives

- **A `Cow<'static, str>` owner.** A mutable alias through `to_mut` and a branch on every read, for what two of the
  owners already give.
- **Validating `&'a str` with a lifetime parameter.** Text stays non-generic; `&'static str` covers literals and leaked
  text.
- **An expansion-time error for an owned source of a `&'static str` target.** Typekin cannot see the source's field type
  there.
- **Requiring Serde's `rc` for `Arc<str>`.** Reading a `String` and converting it costs the same allocation without
  asking the consumer for a feature.
- **Per-group `konst_*` flags, with an error where the owner cannot make a group `const`.** `konst` is the only
  constness setting (ADR 0010), and it makes `const` exactly what the owner can.
- **A public `TEXT_OWNER: u8` with documented indices** (until 2026-12-17; superseded). A name on every text type and a
  number whose meaning lived in docs; the `TextOwner` tag in the `TextDomain` is typed and shared through
  `typekin-proof` (ADR 0026).

## Consequences

- Every text type publishes its owner in its `TextDomain`, and every owner but `&'static str` has `FromStr`
  (`without = from_str` removes it); a consumer's own `FromStr` for a text type conflicts with it.
- A text with `typekin` friends names all four owners in its private `TextOwnerInto` impls, `Arc` included.
- A read-only text chooses `Box<str>` (no capacity), a shared one `Arc<str>` (clones share), a constant one
  `&'static str`; only a `String` text can be edited.
