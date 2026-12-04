**once_cell_polyfill > sync**

# Module: sync

## Contents

**Structs**

- [`OnceLock`](#oncelock)

---

## once_cell_polyfill::sync::OnceLock

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self`
- `fn get(self: &Self) -> Option<&T>`
- `fn get_mut(self: & mut Self) -> Option<& mut T>`
- `fn set(self: &Self, value: T) -> Result<(), T>`
- `fn get_or_init<F>(self: &Self, f: F) -> &T`
- `fn into_inner(self: Self) -> Option<T>`
- `fn take(self: & mut Self) -> Option<T>`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



