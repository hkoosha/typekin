# PLAN_1: future work

Implemented on 2026-11-29 and dropped from this plan:

- §1, error messages in your own wording (`PLAN_2.md` G3 and G4): ADR 0035
  (amendment 2026-11-29) and ADR 0043 (`MIN`, `MAX`, `DOMAIN`).
- §2, the accepted domain (`refine`), with Q38 answered: dependents see the API
  domain (ADR 0041, ADR 0006 amendment).
- §3.1, niche storage (`with = niche_storage`, ADR 0034) and U6 pattern-type
  storage (`with = pattern_storage`, ADR 0039 amendment).
- §3.2, friends' domains below `panic_at = anything`: `_(Foo) via Bar -> Within`
  (ADR 0042).

## What is left

- **Const-callable `valid` callbacks in `refine`** (formerly §2.3 item 7): if
  rustc can evaluate them, a callback could narrow the accepted domain and the
  subset check against `domain` could run as a constant rustc evaluates, as the
  `Within` table check does.
- **Expansions.** `examples/*_exp.rs` were not regenerated (AGENTS.md: only once
  development is done). Stale: `my_counter`, `my_error`, `my_flag`, `my_limit`,
  `my_lit`, `my_nominal`, `my_packed`, `my_panic_at`, `my_proven`, `my_refine`
  (placeholder), `my_sequence`, `my_storage` (placeholder), `my_text`,
  `my_unit`, `my_within`.
