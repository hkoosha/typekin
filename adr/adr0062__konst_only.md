# ADR 0062: `konst` is the only constness setting

- Status: Accepted; amended by ADR 0063
- Date: 2026-12-09
- Related: `typekin-macros/src/zmachinery/zz_lib.rs` (`Konsts`, `KonstRow`, `Konst::enables`),
  `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagGrammar`, `FlagSettings`), `typekin-macros/src/integral/cfg.rs`
  (`Cfg::konst_for`, `konst_friendship`, `WrapperWide::embed`, `embed_rt`), `typekin-macros/src/text/maker.rs`
  (`Cfg::konst_for`, `check_owner`), `typekin-macros/src/text/owner.rs` (`TextOwner::allows`); amends ADR 0015; ADR
  0051, ADR 0056

## Context

ADR 0015 made constness a two-level choice: the master `konst = none | stable | nightly`, and about 35 `konst_*` flags
in `with`/`without` (`konst_add`, `konst_try_make`, `konst_rt`, …) that override it per group of generated items. The
flags each had to be resolved, layered through profiles, kept in agreement with the runtime (an explicit `konst_*` of a
group `rt` provides that disagreed with `konst_rt` was an error), checked against a text owner (a `konst_*` the owner
could not make `const` was an error), forwarded into a bitflag's nested integral (a conflicting nested setting was an
error), and named in `packed`'s rejections. Their only use was mixed constness: one nightly group `const` on an
otherwise stable type, or one stable group off. The owner's review: keep only `konst = none | stable | nightly`.

## Decision

- `with`/`without` take no `konst_*` names: such a name is an unknown flag in every family.
- The master alone decides: `none` makes no group `const`, `stable` the groups stable Rust allows (`KonstRow::stable`:
  `core_float`, `core_int`, `text_access`, `try_make`, `value`), `nightly` every group.
- What typekin itself rules out still holds: a text owner turns off what it cannot make `const` (`TextOwner::allows`,
  formerly `konst_refusal`), and a group the runtime provides follows its trait impls (`konst_rt`, on under `nightly`).
- `Konsts` stays as the internal constness group of each generated item; its rows keep only whether `stable` enables
  them. `KonstFlags`, `KonstFamily`, `Konsts::of_in` and `flag`, `check_runtime_konsts`, and `RUNTIME_KONSTS` are gone.
- `konst_friendship` is `konst = nightly`: friendship is `const` exactly when every nightly group is.

## Consequences

- A type that needs one nightly group `const` (a `const` `Default`, `const` operators, `const impl` of the runtime
  traits) takes `konst = nightly` and the gates every nightly group needs (`const_trait_impl`, `const_cmp`, `const_ops`,
  `const_convert`, `const_clone`, `const_destruct`, `derive_const`, plus `const_default` where a `Default` is
  generated).
- A `valid` callback that is not a `const fn` needs `konst = none`; `without = konst_try_make` no longer exists. The
  same holds for `parsed` beside a `&'static str` text, whose diagnostic now says `konst = none`. (Amended by ADR 0063:
  `konst = read` keeps the reads `const` beside such a callback.)
- Fewer diagnostics: the runtime-agreement, owner-refusal, and nested-conflict errors had nothing left to check.
- Comments still name groups `konst_{name}` (`konst_value`, `konst_rt`); they are not syntax.

## Rejected alternatives

- **Keep a few overrides** (`konst_default`, `konst_rt`). They are the most useful ones, but each still needs the
  layering and agreement checks; `konst = nightly` already enables them.
- **Collapse `Konsts` into two classes.** Operator rows use the groups (`Math`, `Bit`) beyond constness, and the text
  owner and runtime rules refine single groups; the enum costs nothing once nothing parses it.
