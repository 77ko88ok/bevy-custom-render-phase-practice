**windows_strings > hstring_builder**

# Module: hstring_builder

## Contents

**Structs**

- [`HStringBuilder`](#hstringbuilder) - An [HSTRING] builder that supports preallocating the `HSTRING` to avoid extra allocations and copies.

---

## windows_strings::hstring_builder::HStringBuilder

*Struct*

An [HSTRING] builder that supports preallocating the `HSTRING` to avoid extra allocations and copies.

This is similar to the `WindowsPreallocateStringBuffer` function but implemented directly in Rust for efficiency.
It is implemented as a separate type since [HSTRING] values are immutable.

**Tuple Struct**: `()`

**Methods:**

- `fn new(len: usize) -> Self` - Creates a preallocated `HSTRING` value.
- `fn trim_end(self: & mut Self)` - Shortens the string by removing any trailing 0 characters.
- `fn as_bytes_mut(self: & mut Self) -> & mut [u8]` - Allows the `HSTRING` to be constructed from bytes.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut [u16]`
- **Deref**
  - `fn deref(self: &Self) -> &[u16]`



