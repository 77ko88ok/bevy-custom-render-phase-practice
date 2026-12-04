**font_types > uint24**

# Module: uint24

## Contents

**Structs**

- [`TryFromUint24Error`](#tryfromuint24error) - Indicates an error converting an integer value into a Uint24 due to overflow.
- [`Uint24`](#uint24) - 24-bit unsigned integer.

---

## font_types::uint24::TryFromUint24Error

*Struct*

Indicates an error converting an integer value into a Uint24 due to overflow.

**Unit Struct**



## font_types::uint24::Uint24

*Struct*

24-bit unsigned integer.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u32) -> Uint24` - Create from a u32. Saturates on overflow.
- `fn checked_new(raw: u32) -> Option<Uint24>` - Create from a u32, returning `None` if the value overflows.
- `fn to_u32(self: Self) -> u32` - Returns this value as an unsigned 32-bit integer.
- `fn to_be_bytes(self: Self) -> [u8; 3]`
- `fn from_be_bytes(bytes: [u8; 3]) -> Self`

**Traits:** Copy, Zeroable, NoUninit, Eq, AnyBitPattern

**Trait Implementations:**

- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 3]`
  - `fn from_raw(raw: [u8; 3]) -> crate::Uint24`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: usize) -> Result<Self, <Self as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



