**naga > arena > handle**

# Module: arena::handle

## Contents

**Structs**

- [`BadHandle`](#badhandle)
- [`Handle`](#handle) - A strongly typed reference to an arena item.

---

## naga::arena::handle::BadHandle

*Struct*

**Fields:**
- `kind: &'static str`
- `index: usize`



## naga::arena::handle::Handle

*Struct*

A strongly typed reference to an arena item.

A `Handle` value can be used as an index into an [`Arena`] or [`UniqueArena`].

[`Arena`]: super::Arena
[`UniqueArena`]: super::UniqueArena

**Generic Parameters:**
- T

**Methods:**

- `fn index(self: Self) -> usize` - Returns the index of this handle.
- `fn write_prefixed(self: &Self, formatter: & mut fmt::Formatter, prefix: &'static str) -> fmt::Result` - Write this handle's index to `formatter`, preceded by `prefix`.

**Traits:** Eq, ForDebugWithTypes, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



