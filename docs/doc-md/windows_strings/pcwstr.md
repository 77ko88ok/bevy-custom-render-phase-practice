**windows_strings > pcwstr**

# Module: pcwstr

## Contents

**Structs**

- [`PCWSTR`](#pcwstr) - A pointer to a constant null-terminated string of 16-bit Unicode characters.

---

## windows_strings::pcwstr::PCWSTR

*Struct*

A pointer to a constant null-terminated string of 16-bit Unicode characters.

**Tuple Struct**: `(*const u16)`

**Methods:**

- `fn from_raw(ptr: *const u16) -> Self` - Construct a new `PCWSTR` from a raw pointer
- `fn null() -> Self` - Construct a null `PCWSTR`
- `fn as_ptr(self: &Self) -> *const u16` - Returns a raw pointer to the `PCWSTR`
- `fn is_null(self: &Self) -> bool` - Checks whether the `PCWSTR` is null
- `fn len(self: &Self) -> usize` - String length without the trailing 0
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the string length is zero, and `false` otherwise.
- `fn as_wide(self: &Self) -> &[u16]` - String data without the trailing 0
- `fn to_string(self: &Self) -> core::result::Result<String, alloc::string::FromUtf16Error>` - Copy the `PCWSTR` into a Rust `String`.
- `fn to_hstring(self: &Self) -> HSTRING` - Copy the `PCWSTR` into an `HSTRING`.
- `fn display(self: &Self) -> impl Trait` - Allow this string to be displayed.

**Traits:** Eq, Copy

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



