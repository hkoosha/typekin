# ADR 0014: Composing numeric overlays

- Status: Accepted

## Context

A sequence number wraps. A position on that sequence can be subtracted from another position but not added to it.
Subtraction still has to wrap. A single choice between a circular number and a point cannot express both requirements.

## Decision

### A layer can have no opinion

The position needs one decision from each role. Taking the entire configuration of the last role would lose wrapping.
Taking the intersection of permitted operations would keep every earlier prohibition forever, even when a later role
explicitly asks for an operation back. The useful unit of composition is a single setting with three possibilities:
enable, disable or inherit.

For example, `[circular, point]` retains wrapping subtraction and circular precedence but excludes addition. The point
layer rules out sums of positions; it says nothing about how subtraction computes. In `[point, circular]` the circular
layer explicitly restores addition. Similarly, a nominal identifier can suppress formatting and ordering, and a later
integer layer can restore ordering without restoring every formatting choice.

Each setting starts with the family default. An adjustment inside an overlay belongs to that layer and can be superseded
with it. A declaration-wide adjustment expresses a choice about the final type, so it takes precedence over the list.
Only overlays choose the operators and role-specific operations. A friend supplies an operand, not permission to add
positions (ADR 0024). Likewise, `checked` changes how failure is reported without choosing how to compute (ADR 0008).

### Storage is one more setting

How a value is held is independent of how it computes (ADR 0012). A position on a sequence may need a spare bit pattern
for `None`; that says nothing about subtraction. The three possibilities above fit without an exception: most layers
inherit the storage, and a storage overlay sets it while inheriting everything else. `[circular, point, niche_storage]`
is the position above with a niche, in any order. Two storage overlays make competing choices, so the later one holds.

This is why storage overlays are the only ones that an embedded bitflag value admits. A set of flags has no arithmetic
for a role to choose, but it is still held somewhere.

### Permission for unsafe code is one more setting

Whether generated code may use `unsafe` (ADR 0011) is independent of both. The overlay `unsafe` has a say on that alone
and inherits everything else. It selects no arithmetic and no storage: where the list leaves the storage open, the
automatic rule takes the permission into account (ADR 0012). No other layer has a say on it, so its position never
matters. `[sequential, unsafe]` and `[unsafe, sequential]` are the same type.

A text, a packed record and a set of flags have no role to choose, but their authors face the same question. These types
take this one overlay and no other. An embedded bitflag value does not take it. It belongs to the enum, so the
permission on the enum covers it, and two places for one answer could disagree.

### Conflicts concern the resulting type

Consider a counter. It starts at the least accepted value and advances by exactly one. A hole stops the count: jumping
over it would make a successful step indistinguishable from several increments. Exhaustion must also be distinguishable
from returning to the start.

This explains why the counter API cannot coexist with circular arithmetic, but need not exclude every role that changes
addition. `[counter, sequential]` keeps unit increments and restores ordinary sequential arithmetic. An intermediate
setting that a later layer replaces cannot cause a contradiction in the final type. Compatibility therefore depends on
the resolved choices, not just the names present in the list.

## Rejected alternatives

- **One profile per combination, or wholesale profile replacement.** The former needs a separate name for each
  combination; the latter loses the arithmetic of the space a point belongs to.
- **Removal-only layers.** A later role could not restore the operations that define it.
- **Individual operator switches.** A request for arbitrary addition on a counter would need rules separate from those
  for composing numeric roles.
- **An implicit `int` layer.** Inheriting family defaults would count as selecting arithmetic even on an embedded
  bitflag value that admits no arithmetic overlay.
- **Separate entry points for modifiers.** Reporting, range iteration and the permission for unsafe code would each
  require variants of unrelated roles, including combinations of those modifiers.

## Consequences

Order matters only where layers make competing choices. A later role need not restore everything an earlier one removed:
`[nominal, int]` restores operators and ordering but leaves the restrictions on conversions and formatting in place. A
role name alone therefore does not describe the resulting type.
