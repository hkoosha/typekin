# ADR 0022: Function groups and opt-outs

- Status: Accepted

## Context

Callers need room to supply their own traits and methods. Removing one generated name can also break another impl,
change method lookup or disable a validation path. A useful configuration boundary must work both for inherent methods
and for shared traits that supply several methods at once.

## Decision

Generate the usual API by default. Let `with` and `without` select independently useful traits and groups, not
individual functions. Use the same boundaries in every expansion mode. Shared facet traits are the default;
`without = external` changes where code lives, not what a group means (ADR 0038).

Group operations by purpose, not by the Rust release that makes them const. A single group can contain methods that
become const at different compiler baselines, and one baseline can affect unrelated groups. `konst` selects compiler
compatibility for the declaration; `with` and `without` do not select constness within a group (ADR 0010).

- A trait and its named conveniences belong together. For example, `into` owns the target's `From` impl and the
  corresponding `into_*` methods; `try_into` owns fallible conversions and the `try_into_*` names.
- Group primitive methods by purpose, keeping related constants and checked methods with them. Ordinary bit, byte and
  math operations suit general integers. Specialized arithmetic families such as `wrapping_*` are opt-ins, independent
  of the arithmetic chosen for `+`. Text methods follow the capabilities of their owner.
- The role of a number determines its operator set and operations such as mapping or counting (ADR 0014). Operator
  checked forms follow ADR 0021. Friend declarations grant capabilities, not switches for individual protocol traits. An
  explicit friend that grants nothing is a mistake in a wrapper declaration.
- Preserve the construction, raw access, layout and copying contracts of the family. They are not optional helpers.
  Generated code must not call a public method that can be switched off independently of its caller. Read the value
  directly through the guaranteed interface instead.

Check requests against the resolved declaration. Reject unknown flags, duplicate settings and contradictory choices
within one layer. Drop an inapplicable default, but diagnose an unsatisfied explicit `with` at the request. For
instance, disabling `PartialEq` removes default `PartialOrd` too; explicitly asking for both that removal and
`PartialOrd` is an error. Disabling a known group that is already absent is harmless.

Permit a supported caller derive only when it does not compete with a generated impl. For example, `without = debug`
makes room for `#[derive(Debug)]`. Treat `Default` as a request for validated construction (ADR 0018). Typekin owns
representation. Allow documentation, lint controls and explicitly supported attributes only: an arbitrary attribute
could reshape the item or introduce unchecked construction.

## Evidence

In paired checks of 100 inline `u32` wrappers, leaving wrapping, saturating, overflowing and strict method groups out of
the default saves about 15% of check time and 16% of expansion bytes compared with enabling all four. With validated
wrappers the savings are about 16–17% and 18%, respectively. These measurements support separating specialized groups,
not individual method switches.

## Rejected alternatives

- **Remove functions one by one.** A shared trait brings all its methods. Inline-only switches would need a separate
  configuration language and dependency rules for every checked twin, conversion and constructor. Removing `try_make`,
  for example, also undermines compile-time validation by consumers.
- **Leave missing dependencies for rustc to diagnose.** Removing an inherent `as_str` can redirect a generated `Deref`
  call through dereferencing itself. Method lookup can silently introduce recursion instead of a useful compile error.
- **Separate automatic and manual macros.** Two expansion paths duplicate the rules for generics, layout and validation
  while offering less control than composable groups.
- **Expose protocol and representation switches.** Removing a required friend trait breaks its consumers; removing an
  unused one changes nothing. Reconciling a second `repr` or optional numeric `Copy` conflicts with the guarantees other
  wrappers rely on (ADR 0019).

## Consequences

A caller replacing `count_ones` opts out of `core_bits` and supplies any other methods in that group they still need.
This costs more than a single override but keeps the supported combinations independent of private helper names and
prevents an opt-out from weakening validation.
