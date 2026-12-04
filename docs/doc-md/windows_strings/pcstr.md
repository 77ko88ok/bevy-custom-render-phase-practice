**windows_strings > pcstr**

# Module: pcstr

## Contents

**Structs**

- [`PCSTR`](#pcstr) - A pointer to a constant null-terminated string of 8-bit Windows (ANSI) characters.

---

## windows_strings::pcstr::PCSTR

*Struct*

A pointer to a constant null-terminated string of 8-bit Windows (ANSI) characters.

**Tuple Struct**: `(*const u8)`

**Methods:**

- `fn from_raw(ptr: *const u8) -> Self` - Construct a new `PCSTR` from a raw pointer
- `fn null() -> Self` - Construct a null `PCSTR`
- `fn as_ptr(self: &Self) -> *const u8` - Returns a raw pointer to the `PCSTR`
- `fn is_null(self: &Self) -> bool` - Checks whether the `PCSTR` is null
- `fn as_bytes(self: &Self) -> &[u8]` - String data without the trailing 0
- `fn to_string(self: &Self) -> core::result::Result<String, alloc::string::FromUtf8Error>` - Copy the `PCSTR` into a Rust `String`.
- `fn display(self: &Self) -> impl Trait` - Allow this string to be displayed.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



