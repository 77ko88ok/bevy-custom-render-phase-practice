**windows_strings > hstring**

# Module: hstring

## Contents

**Structs**

- [`HSTRING`](#hstring) - An ([HSTRING](https://docs.microsoft.com/en-us/windows/win32/winrt/hstring))

---

## windows_strings::hstring::HSTRING

*Struct*

An ([HSTRING](https://docs.microsoft.com/en-us/windows/win32/winrt/hstring))
is a reference-counted and immutable UTF-16 string type.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Create an empty `HSTRING`.
- `fn from_wide(value: &[u16]) -> Self` - Create a `HSTRING` from a slice of 16 bit characters (wchars).
- `fn to_string_lossy(self: &Self) -> String` - Get the contents of this `HSTRING` as a String lossily.
- `fn to_os_string(self: &Self) -> std::ffi::OsString` - Get the contents of this `HSTRING` as a OsString.

**Traits:** Sync, Send, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Drop**
  - `fn drop(self: & mut Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&std::ffi::OsStr) -> bool`
- **From**
  - `fn from(value: HStringBuilder) -> Self`
- **From**
  - `fn from(value: &std::ffi::OsString) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: std::ffi::OsString) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &[u16]`
- **PartialEq**
  - `fn eq(self: &Self, other: &std::ffi::OsStr) -> bool`
- **From**
  - `fn from(value: &std::ffi::OsStr) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&String) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &&std::ffi::OsString) -> bool`
- **From**
  - `fn from(value: &std::path::Path) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &String) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &std::ffi::OsString) -> bool`
- **From**
  - `fn from(value: &String) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: String) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **From**
  - `fn from(value: &str) -> Self`



