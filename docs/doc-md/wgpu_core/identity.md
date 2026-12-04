**wgpu_core > identity**

# Module: identity

## Contents

**Structs**

- [`IdentityManager`](#identitymanager)

---

## wgpu_core::identity::IdentityManager

*Struct*

**Generic Parameters:**
- T

**Methods:**

- `fn process(self: &Self) -> Id<T>`
- `fn mark_as_used(self: &Self, id: Id<T>) -> Id<T>`
- `fn free(self: &Self, id: Id<T>)`
- `fn new() -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



