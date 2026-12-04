**windows_core > weak**

# Module: weak

## Contents

**Structs**

- [`Weak`](#weak) - `Weak` holds a non-owning reference to an object.

---

## windows_core::weak::Weak

*Struct*

`Weak` holds a non-owning reference to an object.

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new `Weak` object without any backing object.
- `fn upgrade(self: &Self) -> Option<I>` - Attempts to upgrade the weak reference to a strong reference.

**Traits:** Eq, Send, Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



