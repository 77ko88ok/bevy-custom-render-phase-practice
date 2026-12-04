**naga > arena**

# Module: arena

## Contents

**Structs**

- [`Arena`](#arena) - An arena holding some kind of component (e.g., type, constant,

---

## naga::arena::Arena

*Struct*

An arena holding some kind of component (e.g., type, constant,
instruction, etc.) that can be referenced.

Adding new items to the arena produces a strongly-typed [`Handle`].
The arena can be indexed using the given handle to obtain
a reference to the stored item.

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Create a new arena with no initial capacity allocated.
- `fn into_inner(self: Self) -> Vec<T>` - Extracts the inner vector.
- `fn len(self: &Self) -> usize` - Returns the current number of items stored in this arena.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the arena contains no elements.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the items stored in this arena, returning both
- `fn iter_mut_span(self: & mut Self) -> impl Trait` - Returns an iterator over the items stored in this arena, returning both
- `fn drain(self: & mut Self) -> impl Trait` - Drains the arena, returning an iterator over the items stored.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns a iterator over the items stored in this arena,
- `fn append(self: & mut Self, value: T, span: Span) -> Handle<T>` - Adds a new value to the arena, returning a typed handle.
- `fn fetch_if<F>(self: &Self, fun: F) -> Option<Handle<T>>` - Fetch a handle to an existing type.
- `fn fetch_if_or_append<F>(self: & mut Self, value: T, span: Span, fun: F) -> Handle<T>` - Adds a value with a custom check for uniqueness:
- `fn fetch_or_append(self: & mut Self, value: T, span: Span) -> Handle<T>` - Adds a value with a check for uniqueness, where the check is plain comparison.
- `fn try_get(self: &Self, handle: Handle<T>) -> Result<&T, BadHandle>`
- `fn get_mut(self: & mut Self, handle: Handle<T>) -> & mut T` - Get a mutable reference to an element in the arena.
- `fn range_from(self: &Self, old_length: usize) -> Range<T>` - Get the range of handles from a particular number of elements to the end.
- `fn clear(self: & mut Self)` - Clears the arena keeping all allocations
- `fn take(self: & mut Self) -> Self` - Replaces this arena with an empty one, returning the old data.
- `fn get_span(self: &Self, handle: Handle<T>) -> Span`
- `fn check_contains_handle(self: &Self, handle: Handle<T>) -> Result<(), BadHandle>` - Assert that `handle` is valid for this arena.
- `fn check_contains_range(self: &Self, range: &Range<T>) -> Result<(), BadRangeError>` - Assert that `range` is valid for this arena.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, handle: Handle<T>) -> & mut T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, handle: Handle<T>) -> &T`
- **Index**
  - `fn index(self: &Self, range: Range<T>) -> &[T]`
- **Default**
  - `fn default() -> Self`



