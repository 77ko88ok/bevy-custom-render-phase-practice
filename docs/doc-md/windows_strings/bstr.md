**windows_strings > bstr**

# Module: bstr

## Contents

**Structs**

- [`BSTR`](#bstr) - A BSTR string ([BSTR](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/automat/string-manipulation-functions))

---

## windows_strings::bstr::BSTR

*Struct*

A BSTR string ([BSTR](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/automat/string-manipulation-functions))
is a length-prefixed wide string.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Create an empty `BSTR`.
- `fn from_wide(value: &[u16]) -> Self` - Create a `BSTR` from a slice of 16 bit characters (wchars).

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(value: String) -> Self`
- **From**
  - `fn from(value: &str) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &[u16]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **From**
  - `fn from(value: &String) -> Self`



