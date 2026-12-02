# ADR 0056: Text owners

- Status: Accepted
- Date: 2026-12-02
- Related: `src/text_owner.rs` (`TextOwner`, `OwnerRow`, `konst_refusal`,
  `ingress_konsts`, `converted_to`), `src/text.rs` (`TextMaker::check_owner`,
  `konst`, `ingress_konst`, `make_owner_into`, `typekin_owner_checks`,
  `make_from_str`, `make_deserialize`, `TextFlag::FromStr`,
  `TextName::SourceOwner`, `OwnerTrait`), `src/zz_methods_text.rs`
  (`TextGroup`), `src/zz_rt_gen_wrap.rs` (`Text`, `TextString`, `TextEdit`),
  `src/zz_lib.rs` (`Konsts::TryMake` for text); ADR 0021, ADR 0045, ADR 0046,
  ADR 0051, ADR 0053

## Context

`#[typekin::text]` wrapped only a `String`. A text read once and never edited
pays for a mutable buffer it does not use; a text shared between owners clones
its bytes; a text fixed in the source (a tag, a protocol name) cannot be a
constant, since a `String` cannot be built in one on stable (ADR 0053's literal
macro is an expression for that reason).

## Decision

- **One macro, four owners**, chosen by the field type, unqualified as `String`
  was: `String`, `Box<str>`, `Arc<str>`, and `&'static str`. Any other field
  type is the shape error, which now names the four. `TextOwner` is decided once
  at the parse boundary, and every capability that differs is a field of its row
  or a method; emitters never match on the field type. Generated code names
  `Box` and `Arc` through `::std` or `::alloc` as the `std` key says
  (`::alloc::boxed::Box`, `::alloc::sync::Arc`).

- **Capabilities**:

  | | `String` | `Box<str>` | `Arc<str>` | `&'static str` |
  | --- | --- | --- | --- | --- |
  | `try_make(owner)`, `into_inner`, reads, `Deref<str>`, `AsRef<str>`, `Borrow<str>`, `Display`, `Debug`, `Eq`, `Ord`, `Hash`, `Clone`, `Serialize`, friends, literal macro | yes | yes | yes | yes, and `Copy` |
  | `capacity`, `into_bytes`, `map`, `+`, checked edits | yes | no | no | no |
  | `try_from_str`, `FromStr`, `From<&str>`, `Deserialize` | yes | yes | yes | no |
  | `Default` | `const` by `konst_default` | non-`const` | non-`const` | `const` by `konst_default` |
  | `EMPTY` | yes | no | no | yes |
  | `const` reads (`konst_text_access`) | yes | yes | no | yes |
  | `const` `try_make` | nightly (`konst_text`) | never | never | stable (`konst_try_make`) |

- **What an owner cannot have is off by default**; an explicit `with` of it is
  an error at the flag naming the owner: `with = from_str` on `&'static str`
  ("the input does not live for `'static`"), and a `konst_*` the owner cannot
  make `const` (`TextOwner::konst_refusal`: reads of an `Arc<str>`, anything
  that takes a `Box<str>` or `Arc<str>` by value, whose destructors are not
  `const` even on nightly, and `konst_try_make` on a `String`). A removal of a
  function the owner does not generate is the existing removal error.

- **`FromStr`** is new for text (flag `from_str`, on): `try_make` of the owner
  built from the `&str`, with `try_make`'s error. `&'static str` has none.

- **Serde**: `Serialize` writes `str` for every owner; `Deserialize` reads a
  `String`, validates it, and converts it (`From`), so Serde's `rc` feature is
  not needed. `with = serde` on `&'static str` is accepted and generates
  `Serialize` only.

- **Constness**: `konst_try_make` (the integral flag's row, now also a text
  flag; stable, on under `konst = stable`) makes a `&'static str` text's
  `is_valid`, `try_make`, `into_inner`, the error's `message()`, and the literal
  macro's constructor `const`; the others keep `konst_text`. A literal `domain`
  then compares with the byte loop `same` (`str`'s `==` is not `const` on
  stable). The literal macro of a `&'static str` text therefore yields a
  constant: `pub const DRAFT: Stage = stage!("draft");`. Typekin never drops
  `const` because of what validation calls: a non-`const` `valid` callback is
  rustc's error (`without = konst_try_make` turns it off), and `parsed`, never
  `const`, beside a `const` `try_make` is an error at its type naming that flag.

- **Friends**: a callback `Make` friend returns the target's owner. A `typekin`
  friend converts the source's `into_inner()` to the target's owner through a
  private trait the target declares in its scope (`TextOwnerInto`, one impl per
  owner): the same owner moves (`const` with the friendship), owned to owned and
  `&'static str` to owned convert with `From`, `Arc<str>` copies through `&str`.
  A source's owner is unknown at expansion, so every text publishes
  `__TYPEKIN_TEXT_V1_OWNER`, and a `&'static str` target checks it in a
  `const _` item `cargo check` evaluates:
  `Label: cannot borrow a `String` source for `'static`: Draft`. The impl for an
  owned source panics, which the check makes unreachable. Implied-validation
  skipping is unchanged.

- **Runtime** (amends ADR 0051): `Text: Typekin` requires `as_str` and has
  `as_bytes`, `len`, `is_empty`; it needs no runtime feature.
  `TextString: Text + Typekin<Raw = String>` (feature `alloc`) requires
  `as_string` and has `capacity` and `into_bytes`; `TextEdit: TextString` keeps
  the edits. Every owner implements `Typekin` and `Text`; a `String` text also
  `TextString` and `TextEdit`. `rt::serde::serialize_text` serves every owner.

- **Unchanged**: validation, messages, `error = Name` (zero-sized or the parts
  enum, never the rejected value), `hide_in`, the published constants,
  enforcement, `std = false`.

## Consequences

- Every text type publishes `__TYPEKIN_TEXT_V1_OWNER`, and a `String` text gains
  `FromStr` (`without = from_str` removes it); a consumer's own `FromStr` for a
  text type now conflicts.
- A text with `typekin` friends names all four owners in its private
  `TextOwnerInto` impls, `Arc` included.
- Hand-written `Text` impls implement `as_str` (and `TextString::as_string` for
  a `String`); generic code that edited through `Text` bounds on `TextEdit` or
  `TextString`.
- Every expansion with a text type is stale (`my_text_exp.rs`,
  `my_text_constraints_exp.rs`, `my_parsed_exp.rs`, `my_error_exp.rs`, and
  `my_rt_exp.rs`, which also implements the split traits).

## Rejected alternatives

- **A `Cow<'static, str>` owner**: a mutable alias through `to_mut` and a branch
  on every read, for what two of the owners already give.
- **Validating `&'a str` with a lifetime parameter**: text stays non-generic;
  `&'static str` covers literals and leaked text.
- **An expansion-time error for an owned source of a `&'static str` target**:
  typekin cannot see the source's field type there.
- **Requiring Serde's `rc` for `Arc<str>`**: reading a `String` and converting
  it costs the same allocation without asking the consumer for a feature.
