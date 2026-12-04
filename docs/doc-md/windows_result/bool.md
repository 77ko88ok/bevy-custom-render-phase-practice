**windows_result > bool**

# Module: bool

## Contents

**Structs**

- [`BOOL`](#bool) - A 32-bit value representing boolean values and returned by some functions to indicate success or failure.

---

## windows_result::bool::BOOL

*Struct*

A 32-bit value representing boolean values and returned by some functions to indicate success or failure.

**Tuple Struct**: `(i32)`

**Methods:**

- `fn as_bool(self: Self) -> bool` - Converts the [`BOOL`] to a [`prim@bool`] value.
- `fn ok(self: Self) -> Result<()>` - Converts the [`BOOL`] to [`Result<()>`][Result<_>].
- `fn unwrap(self: Self)` - Asserts that `self` is a success code.
- `fn expect(self: Self, msg: &str)` - Asserts that `self` is a success code using the given panic message.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(value: bool) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &bool) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: &bool) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



