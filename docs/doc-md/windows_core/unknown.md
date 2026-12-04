**windows_core > unknown**

# Module: unknown

## Contents

**Structs**

- [`IUnknown`](#iunknown) - Base interface for all COM interfaces.

---

## windows_core::unknown::IUnknown

*Struct*

Base interface for all COM interfaces.

All COM interfaces (and thus WinRT classes and interfaces) implement
[IUnknown](https://docs.microsoft.com/en-us/windows/win32/api/unknwn/nn-unknwn-iunknown)
under the hood to provide reference-counted lifetime management as well as the ability
to query for additional interfaces that the object may implement.

**Tuple Struct**: `()`

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: IInspectable) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



