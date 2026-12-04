**font_types > int24**

# Module: int24

## Contents

**Structs**

- [`Int24`](#int24) - 24-bit unsigned integer.

---

## font_types::int24::Int24

*Struct*

24-bit unsigned integer.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: i32) -> Int24` - Create from a i32. Saturates on overflow.
- `fn checked_new(raw: i32) -> Option<Int24>` - Create from a i32, returning `None` if the value overflows.
- `fn to_i32(self: Self) -> i32` - Returns this value as an unsigned 32-bit integer.
- `fn to_be_bytes(self: Self) -> [u8; 3]`
- `fn from_be_bytes(bytes: [u8; 3]) -> Self`

**Traits:** Copy, AnyBitPattern, Zeroable, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 3]`
  - `fn from_raw(raw: [u8; 3]) -> crate::Int24`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



