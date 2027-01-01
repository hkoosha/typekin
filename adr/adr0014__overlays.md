# ADR 0014: Composing a type from overlays

- Status: Accepted

## Context

A sequence number wraps. A position on that sequence can be subtracted from another position but not added to it.
Subtraction still has to wrap. A single choice between a circular number and a point cannot express both requirements.

The same number may also have to print itself and go through Serde. Neither says anything about how it computes, but the
author states all of it about one type.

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

Each setting starts with the family default. The last layer with an opinion on it holds. Only overlays choose the
operators and role-specific operations. A friend supplies an operand, not permission to add positions (ADR 0024).
Likewise, `checked` changes how failure is reported without choosing how to compute (ADR 0008).

### Roles decide many things, features add one

Two kinds of layers are needed, because authors think in two ways about a type. "This is a sequence number" settles many
questions at once: the arithmetic, which operators make sense, whether raw numbers take part in them, whether the values
are ordered. That is a **role**. It may turn things off, since a role is as much about what a type must not do. "This
type can be printed" settles one question. That is a **feature**: one group of traits or methods, and it only ever turns
that group on.

Both are names in the same list. `overlay = [sequential, display, serde]` reads as what the type is and has, and no
second mechanism has to be combined with the first. The list already has a rule for competing opinions, and features
need no other. A feature after a role brings back what the role turned off: a nominal identifier has no number
formatting, and `[nominal, number_format]` has it. In the other order the role has the last word.

A feature is a group because its members are used together. Whoever wants a type in a map needs `Eq` and `Hash`, and
whoever reads a value with Serde usually writes it too. Groups keep a declaration short, and they make the small
differences between types visible where they matter. To leave out a single member, `without` names it (ADR 0022).

An overlay is only its name. It takes no settings of its own, because then the same question could be answered in two
places of one declaration. A choice that goes with one feature, such as where the mathematical functions of a float come
from, is a property of the type.

A type may be unable to have a feature: a circular number has no linear order. Naming the feature is then an error at
its name, because the author means to use it. If the feature is only a default, it is left out silently, since nobody
asked for it. Where a type can have a part of a group, it gets that part. A float that admits NaN has `PartialEq` but
neither `Eq` nor `Hash`.

### Storage is one more setting

How a value is held is independent of how it computes (ADR 0012). A position on a sequence may need a spare bit pattern
for `None`; that says nothing about subtraction. The three possibilities above fit without an exception: most layers
inherit the storage, and a storage overlay sets it while inheriting everything else. `[circular, point, niche_storage]`
is the position above with a niche, in any order. Two storage overlays make competing choices, so the later one holds.

An embedded bitflag value admits storage overlays and features, but no role. A set of flags has no arithmetic for a role
to choose, but it is still held somewhere, and it can be printed or compared.

### Permission for unsafe code is one more setting

Whether generated code may use `unsafe` (ADR 0011) is independent of both. The overlay `unsafe` has a say on that alone
and inherits everything else. It selects no arithmetic and no storage: where the list leaves the storage open, the
automatic rule takes the permission into account (ADR 0012). No other layer has a say on it, so its position never
matters. `[sequential, unsafe]` and `[unsafe, sequential]` are the same type.

A text, a packed record and a set of flags have no role to choose, but their authors face the same question. These types
take this overlay beside the features that they have. An embedded bitflag value does not take it. It belongs to the
enum, so the permission on the enum covers it, and two places for one answer could disagree.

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
- **A second key that turns things on, such as `with = display`.** It does what a feature does, so every declaration has
  two ways to say one thing. They also need a rule about which one wins against a role. If the key always wins, a later
  role cannot take back what an earlier setting turned on; if the order decides, the key is an overlay under another
  name.
- **Settings in the body of an overlay, such as `circular { with = core_bits }`.** They adjust one layer, and a later
  layer can replace them together with it. But the same type results from naming the feature after the role. A reader of
  the body has to work out which of three places holds for each setting: the body, a later overlay, or the type.
- **Roles and features under different keys.** A feature that brings back what a role turned off has to come after it.
  Two keys have no order between them.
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

A group is the smallest thing that a feature can add. A type that needs `LowerHex` after a role turned it off gets the
other number formats as well, unless `without` names them.
