**windows_core > array**

# Module: array

## Contents

**Structs**

- [`Array`](#array) - A WinRT array stores elements contiguously in a heap-allocated buffer.

---

## windows_core::array::Array

*Struct*

A WinRT array stores elements contiguously in a heap-allocated buffer.

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Creates an empty array.
- `fn with_len(len: usize) -> Self` - Creates an array of the given length with default values.
- `fn from_slice(values: &[<T as >::Default]) -> Self` - Creates an array by copying the elements from the slice.
- `fn from_raw_parts(data: *mut <T as >::Default, len: u32) -> Self` - Creates an array from a pointer and length. The `len` argument is the number of elements, not the number of bytes.
- `fn as_slice(self: &Self) -> &[<T as >::Default]` - Returns a slice containing the entire array.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the array is empty.
- `fn len(self: &Self) -> usize` - Returns the length of the array.
- `fn clear(self: & mut Self)` - Clears the contents of the array.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut [<T as >::Default]`
- **Deref**
  - `fn deref(self: &Self) -> &[<T as >::Default]`
- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`



