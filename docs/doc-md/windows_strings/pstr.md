**windows_strings > pstr**

# Module: pstr

## Contents

**Structs**

- [`PSTR`](#pstr) - A pointer to a null-terminated string of 8-bit Windows (ANSI) characters.

---

## windows_strings::pstr::PSTR

*Struct*

A pointer to a null-terminated string of 8-bit Windows (ANSI) characters.

**Tuple Struct**: `(*mut u8)`

**Methods:**

- `fn from_raw(ptr: *mut u8) -> Self` - Construct a new `PSTR` from a raw pointer
- `fn null() -> Self` - Construct a null `PSTR`
- `fn as_ptr(self: &Self) -> *mut u8` - Returns a raw pointer to the `PSTR`
- `fn is_null(self: &Self) -> bool` - Checks whether the `PSTR` is null
- `fn as_bytes(self: &Self) -> &[u8]` - String data without the trailing 0
- `fn to_string(self: &Self) -> core::result::Result<String, alloc::string::FromUtf8Error>` - Copy the `PSTR` into a Rust `String`.
- `fn display(self: &Self) -> impl Trait` - Allow this string to be displayed.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



