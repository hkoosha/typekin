---
type: skill
title: "Fast checks only"
description: "never run slow tests without the user's permission; only when the user explicitly activates fast."
sources:
  - resource: "/governance/testing.md"
tags: [procedure, testing]
x-agent-activation: explicit
---
# Fast checks only

Use this procedure only when the user explicitly activates fast. It then holds for the rest of the session, until the user turns it off.

## Expected result

No slow test, `nightly` lane or doctest runs without the user's permission. The report names the slow checks that a change needs but that did not run.

Follow [testing](../governance/testing.md#fast-and-slow-tests) and [skill selection](../composability.md).
