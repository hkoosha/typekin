# PLAN_4: error messages with your own wording

Status (2026-11-28): idea only, nothing designed or implemented.

## 1. Goal

- Error messages with your own wording: typekin's errors name the type and
  range (Percent: value 500 not in 0..=100), but you can't supply your own noun
  or message. Adding that would delete the pixels! macro in face.rs (it
  restates each range and adds const assertions to keep them in sync) and
  FaceText's hand-written serde impls.

## 2. Open points

- ADR 0035 makes every panic message a literal `{Type}: {subject} {verdict}`
  that is never formatted and never carries the value, so today's message reads
  `Percent: value not in 0..=100`, without `500`. The design has to say whether
  your own wording stays a literal without the value, or whether it reopens ADR
  0035.
- `face.rs` and `FaceText` are not in this repository. Name the consumer crate
  they come from, so that the design can check that it covers both uses: the
  ranges `pixels!` restates, and the serde impls.
- Serde still reports `"invalid value"` (PLAN_1.md §13). Your own wording
  reaching Serde's errors would cover that future work too.
