# PLAN_0: open loose ends, consolidated

Status (2026-11-29): every item is closed. What each became:

## 1. Closed

### 1.1 Missing diagnostics

- **Friend flags that break the protocol.** Turning off `friend_seal`,
  `friendzone_seal` or a `friendzone_friend_*` flag while something still uses
  what it removes is an error at the flag (`Maker::reject_broken_protocol`,
  `src/integral_friend.rs`; ADR 0008). `friendzone_friend_math_ops`, `_math_bit`
  and `_rel` broke the expansion the same way and are covered too. Tests:
  `src/unit/t_integral.rs` (`friend_seal_is_needed_by_…` and siblings).
- **Text friends without capabilities.** An error at the source type
  (`src/text.rs` `parse_friends`; ADR 0021, ADR 0008). The e2e fixture
  `CapabilityFreeFriendText` and its test are gone; test:
  `src/unit/t_text.rs` `rejects_friend_without_capabilities_at_its_source`.

### 1.2 Diagnostic placement

- **"unknown attribute" points at the key** (`zz_lib::parse_inner`). Test:
  `src/unit/t_integral.rs` `reports_unknown_attribute_at_its_key`.

### 1.3 Generated code

- **`#[track_caller]`.** Constructors that return a rejected value as `Err`
  (`try_make`, `try_map`, `_or_err`, friend `try_make`, a `typekin` friend's
  own, operator forms passing a failure on) drop it where the storage refuses
  into that `Err` (`Maker::rejecting_write_panics`; ADR 0039). Test:
  `track_caller_leaves_constructors_whose_storage_refuses_into_err`.
- **Enum storage's zero-free construction.** `StoragePlan::refusable` covers
  enum storage: validated construction joins `__typekin_store`'s `None` to
  validation's rejection. Measured: identical at opt-level 3, never longer and
  shorter at 1 and s under `unsafe_code = deny`; the assembly cases pass
  unchanged (ADR 0038).
- **Prelude coverage gaps.** `derive`/`derive_const` are emitted by path
  (`zz_lib::derive_attr`); the shadowing fixture shadows `derive` and holds a
  `text(std = false)` item through the `e2e` crate's `extern crate alloc` (ADR
  0016).

### 1.4 Documentation

- **Arena citations in ADRs.** The plans ADRs 0010 and 0012 cite are archived
  as `arena/fin/PLAN_FACETS.md` and `arena/fin/PLAN_GENERICS.md` and pinned
  with the `arena@<sha>:<file>` form; ADR 0016's arena copies are pinned the
  same way.

### 1.5 Open question

- **`circular` keeps its linear conversions** (the user's answer; ADR 0011,
  rejected alternatives).

## 2. Stale expansions

Every checked-in `examples/*_exp.rs` is stale (derives by path; enum storage
and `#[track_caller]` changes where they apply). Regenerate with the
`just <name>-expand` recipes once development is confirmed done.
