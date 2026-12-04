**windows_core > out_ref**

# Module: out_ref

## Contents

**Structs**

- [`OutRef`](#outref) - A borrowed type with the same memory layout as the type itself that can be used to construct ABI-compatible function signatures.

---

## windows_core::out_ref::OutRef

*Struct*

A borrowed type with the same memory layout as the type itself that can be used to construct ABI-compatible function signatures.

This is a mutable version of [Ref] meant to support out parameters.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn is_null(self: &Self) -> bool` - Returns `true` if the argument is null.
- `fn write(self: Self, value: <T as >::Default) -> Result<()>` - Overwrites a memory location with the given value without reading or dropping the old value.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(from: &'a  mut <T as >::Default) -> Self`



