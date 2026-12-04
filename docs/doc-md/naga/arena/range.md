**naga > arena > range**

# Module: arena::range

## Contents

**Structs**

- [`BadRangeError`](#badrangeerror)
- [`Range`](#range) - A strongly typed range of handles.

---

## naga::arena::range::BadRangeError

*Struct*



## naga::arena::range::Range

*Struct*

A strongly typed range of handles.

**Generic Parameters:**
- T

**Methods:**

- `fn new_from_bounds(first: Handle<T>, last: Handle<T>) -> Self` - Return a range enclosing handles `first` through `last`, inclusive.
- `fn first_and_last(self: &Self) -> Option<(Handle<T>, Handle<T>)>` - return the first and last handles included in `self`.
- `fn index_range(self: &Self) -> ops::Range<u32>` - Return the index range covered by `self`.
- `fn from_index_range(inner: ops::Range<u32>, arena: &Arena<T>) -> Self` - Construct a `Range` that covers the indices in `inner`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



