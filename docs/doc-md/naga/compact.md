**naga > compact**

# Module: compact

## Contents

**Enums**

- [`KeepUnused`](#keepunused) - Configuration option for [`compact`]. See [`compact`] for details.

**Functions**

- [`compact`](#compact) - Remove most unused objects from `module`, which must be valid.

---

## naga::compact::KeepUnused

*Enum*

Configuration option for [`compact`]. See [`compact`] for details.

**Variants:**
- `No`
- `Yes`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::compact::compact

*Function*

Remove most unused objects from `module`, which must be valid.

Always removes the following unused objects:
- anonymous types, overrides, and constants
- abstract-typed constants
- expressions

If `keep_unused` is `Yes`, the following are never considered unused,
otherwise, they will also be removed if unused:
- functions
- global variables
- named types and overrides

The following are never removed:
- named constants with a concrete type
- special types
- entry points
- within an entry point or a used function:
    - arguments
    - local variables
    - named expressions

After removing items according to the rules above, all handles in the
remaining objects are adjusted as necessary. When `KeepUnused` is `Yes`, the
resulting module should have all the named objects (except abstract-typed
constants) present in the original, and those objects should be functionally
identical. When `KeepUnused` is `No`, the resulting module should have the
entry points present in the original, and those entry points should be
functionally identical.

# Panics

If `module` would not pass validation, this may panic.

```rust
fn compact(module: & mut crate::Module, keep_unused: KeepUnused)
```



