**windows_core > handles**

# Module: handles

## Contents

**Structs**

- [`Owned`](#owned) - A wrapper to provide ownership for handles to automatically drop via the handle's [`Free`] trait.

**Traits**

- [`Free`](#free) - Custom code to free a handle.

---

## windows_core::handles::Free

*Trait*

Custom code to free a handle.

This is similar to the [`Drop`] trait, and may be used to implement [`Drop`], but allows handles
to be dropped depending on context.

**Methods:**

- `free`: Calls the handle's free function.



## windows_core::handles::Owned

*Struct*

A wrapper to provide ownership for handles to automatically drop via the handle's [`Free`] trait.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: T) -> Self` - Takes ownership of the handle.

**Traits:** Eq

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



