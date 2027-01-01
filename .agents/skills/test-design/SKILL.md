---
name: test-design
description: "add or revise tests for observable behavior and boundary cases."
metadata:
  category: testing
  owner: maintainers
  evidence: .agents/okf/governance/testing.md
---
# Test design

Use this procedure to add or revise tests for observable behavior and boundary cases.

## Procedure

1. Name the defect a test must detect. Choose a consumer assertion first; use a unit test or separate crate only for the distinctions in the validation policy.
2. Reuse the nearest fixture and helper. Put single-use inputs inside the test. Do not import examples. Keep one behavior per named test. Use a table only where the rows vary in one kind of input and its result, and name the row in every assertion message; another operation is another test.
3. Bind inputs, perform the operation, then assert its observable result. Assert success before unwrapping when the value is needed; use `unwrap_err()` for a rejection and check the relevant detail. Include the boundaries that distinguish the intended behavior.
4. Register modules in the existing test tree, and gate the module, not the test, on a Cargo feature it needs. Missing tools must fail the check rather than skip a case.

## Verify

Run the focused test in every lane whose features change what it observes, and check that it exercised the intended behavior. Include a negative control when changing absence or fixture machinery.

See [project policy](../../okf/governance/testing.md) and the [command catalog](../../okf/commands.md).
