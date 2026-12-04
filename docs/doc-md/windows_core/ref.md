**windows_core > ref**

# Module: ref

## Contents

**Structs**

- [`Ref`](#ref) - A borrowed type with the same memory layout as the type itself that can be used to construct ABI-compatible function signatures.

---

## windows_core::ref::Ref

*Struct*

A borrowed type with the same memory layout as the type itself that can be used to construct ABI-compatible function signatures.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn is_null(self: &Self) -> bool` - Returns `true` if the argument is null.
- `fn ok(self: &Self) -> Result<&T>` - Converts the argument to a [`Result<&T>`] reference.
- `fn as_ref(self: &Self) -> Option<&T>` - Converts the argument to a [`Option<&T>`] reference.
- `fn unwrap(self: &Self) -> &T` - Converts the argument to a `&T` reference.
- `fn cloned(self: &Self) -> Option<T>` - Converts the argument to an [`Option<T>`] by cloning the reference.

**Trait Implementations:**

- **From**
  - `fn from(from: &'a Option<T>) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(from: &'a T) -> Self`
- **From**
  - `fn from(from: Option<&'a T>) -> Self`
- **Default**
  - `fn default() -> Self`



