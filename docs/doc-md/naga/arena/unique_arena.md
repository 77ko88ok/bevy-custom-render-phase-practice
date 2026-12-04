**naga > arena > unique_arena**

# Module: arena::unique_arena

## Contents

**Structs**

- [`UniqueArena`](#uniquearena) - An arena whose elements are guaranteed to be unique.

---

## naga::arena::unique_arena::UniqueArena

*Struct*

An arena whose elements are guaranteed to be unique.

A `UniqueArena` holds a set of unique values of type `T`, each with an
associated [`Span`]. Inserting a value returns a `Handle<T>`, which can be
used to index the `UniqueArena` and obtain shared access to the `T` element.
Access via a `Handle` is an array lookup - no hash lookup is necessary.

The element type must implement `Eq` and `Hash`. Insertions of equivalent
elements, according to `Eq`, all return the same `Handle`.

Once inserted, elements generally may not be mutated, although a `replace`
method exists to support rare cases.

`UniqueArena` is similar to [`Arena`]: If `Arena` is vector-like,
`UniqueArena` is `HashSet`-like.

[`Arena`]: super::Arena

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Create a new arena with no initial capacity allocated.
- `fn len(self: &Self) -> usize` - Return the current number of items stored in this arena.
- `fn is_empty(self: &Self) -> bool` - Return `true` if the arena contains no elements.
- `fn clear(self: & mut Self)` - Clears the arena, keeping all allocations.
- `fn take(self: & mut Self) -> Self` - Replaces this arena with an empty one, returning the old data.
- `fn get_span(self: &Self, handle: Handle<T>) -> Span` - Return the span associated with `handle`.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the items stored in this arena, returning both
- `fn insert(self: & mut Self, value: T, span: Span) -> Handle<T>` - Insert a new value into the arena.
- `fn replace(self: & mut Self, old: Handle<T>, new: T)` - Replace an old value with a new value.
- `fn get(self: &Self, value: &T) -> Option<Handle<T>>` - Return this arena's handle for `value`, if present.
- `fn get_handle(self: &Self, handle: Handle<T>) -> Result<&T, BadHandle>` - Return this arena's value at `handle`, if that is a valid handle.
- `fn check_contains_handle(self: &Self, handle: Handle<T>) -> Result<(), BadHandle>` - Assert that `handle` is valid for this arena.

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, handle: Handle<T>) -> &T`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **TypeContext**
  - `fn lookup_type(self: &Self, handle: Handle<crate::Type>) -> &crate::Type`
  - `fn type_name(self: &Self, handle: Handle<crate::Type>) -> &str`
  - `fn write_unnamed_struct<W>(self: &Self, inner: &TypeInner, out: & mut W) -> core::fmt::Result`
  - `fn write_override<W>(self: &Self, handle: Handle<crate::Override>, out: & mut W) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



