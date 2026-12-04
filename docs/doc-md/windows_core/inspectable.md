**windows_core > inspectable**

# Module: inspectable

## Contents

**Structs**

- [`IInspectable`](#iinspectable) - Parent interface for all WinRT interfaces.

---

## windows_core::inspectable::IInspectable

*Struct*

Parent interface for all WinRT interfaces.

A WinRT object that may be used as a polymorphic stand-in for any WinRT class, interface, or boxed value.
[`IInspectable`] represents the
[IInspectable](https://docs.microsoft.com/en-us/windows/win32/api/inspectable/nn-inspectable-iinspectable)
interface.

**Tuple Struct**: `(IUnknown)`

**Methods:**

- `fn GetRuntimeClassName(self: &Self) -> Result<HSTRING>` - Returns the canonical type name for the underlying object.
- `fn GetTrustLevel(self: &Self) -> Result<i32>` - Gets the trust level of the current object.

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



