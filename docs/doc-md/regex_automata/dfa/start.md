**regex_automata > dfa > start**

# Module: dfa::start

## Contents

**Enums**

- [`StartKind`](#startkind) - The kind of anchored starting configurations to support in a DFA.

---

## regex_automata::dfa::start::StartKind

*Enum*

The kind of anchored starting configurations to support in a DFA.

Fully compiled DFAs need to be explicitly configured as to which anchored
starting configurations to support. The reason for not just supporting
everything unconditionally is that it can use more resources (such as
memory and build time). The downside of this is that if you try to execute
a search using an [`Anchored`](crate::Anchored) mode that is not supported
by the DFA, then the search will return an error.

**Variants:**
- `Both` - Support both anchored and unanchored searches.
- `Unanchored` - Support only unanchored searches. Requesting an anchored search will
- `Anchored` - Support only anchored searches. Requesting an unanchored search will

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



