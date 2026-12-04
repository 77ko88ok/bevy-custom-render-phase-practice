**zerovec > ule > plain**

# Module: ule::plain

## Contents

**Structs**

- [`RawBytesULE`](#rawbytesule) - A u8 array of little-endian data with infallible conversions to and from &[u8].

---

## zerovec::ule::plain::RawBytesULE

*Struct*

A u8 array of little-endian data with infallible conversions to and from &[u8].

**Generic Parameters:**
- const N

**Tuple Struct**: `([u8; N])`

**Methods:**

- `fn as_unsigned_int(self: &Self) -> u32` - Gets this `RawBytesULE` as a `u32`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`u32`].
- `fn as_signed_int(self: &Self) -> i32` - Gets this `RawBytesULE` as a `u32`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`i32`].
- `fn as_float(self: &Self) -> f32` - Gets this `RawBytesULE` as a `f32`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`f32`].
- `fn from_aligned(value: u32) -> Self` - Converts a `u32` to a `RawBytesULE`. This is equivalent to calling [`AsULE::to_unaligned()`] on [`u32`].
- `fn from_array<const N>(arr: [u32; N]) -> [Self; N]` - Convert an array of `u32` to an array of `RawBytesULE < { size_of :: < u32 > () }>`.
- `fn from_signed(v: i64) -> Self`
- `fn from_unsigned(v: u128) -> Self`
- `fn as_unsigned_int(self: &Self) -> u16` - Gets this `RawBytesULE` as a `u16`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`u16`].
- `fn as_signed_int(self: &Self) -> i16` - Gets this `RawBytesULE` as a `u16`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`i16`].
- `fn from_aligned(value: u16) -> Self` - Converts a `u16` to a `RawBytesULE`. This is equivalent to calling [`AsULE::to_unaligned()`] on [`u16`].
- `fn from_array<const N>(arr: [u16; N]) -> [Self; N]` - Convert an array of `u16` to an array of `RawBytesULE < { size_of :: < u16 > () }>`.
- `fn from_float(v: f32) -> Self`
- `fn from_unsigned(v: u64) -> Self`
- `fn as_unsigned_int(self: &Self) -> u128` - Gets this `RawBytesULE` as a `u128`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`u128`].
- `fn as_signed_int(self: &Self) -> i128` - Gets this `RawBytesULE` as a `u128`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`i128`].
- `fn from_aligned(value: u128) -> Self` - Converts a `u128` to a `RawBytesULE`. This is equivalent to calling [`AsULE::to_unaligned()`] on [`u128`].
- `fn from_array<const N>(arr: [u128; N]) -> [Self; N]` - Convert an array of `u128` to an array of `RawBytesULE < { size_of :: < u128 > () }>`.
- `fn from_signed(v: i32) -> Self`
- `fn as_unsigned_int(self: &Self) -> u64` - Gets this `RawBytesULE` as a `u64`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`u64`].
- `fn as_signed_int(self: &Self) -> i64` - Gets this `RawBytesULE` as a `u64`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`i64`].
- `fn as_float(self: &Self) -> f64` - Gets this `RawBytesULE` as a `f64`. This is equivalent to calling [`AsULE::from_unaligned()`] on [`f64`].
- `fn from_aligned(value: u64) -> Self` - Converts a `u64` to a `RawBytesULE`. This is equivalent to calling [`AsULE::to_unaligned()`] on [`u64`].
- `fn from_array<const N>(arr: [u64; N]) -> [Self; N]` - Convert an array of `u64` to an array of `RawBytesULE < { size_of :: < u64 > () }>`.
- `fn as_bytes(self: &Self) -> &[u8]`
- `fn from_bytes_unchecked_mut(bytes: & mut [u8]) -> & mut [Self]`
- `fn from_signed(v: i16) -> Self`
- `fn from_unsigned(v: u32) -> Self`
- `fn from_float(v: f64) -> Self`
- `fn from_signed(v: i128) -> Self`
- `fn from_unsigned(v: u16) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: i64) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **From**
  - `fn from(value: i128) -> Self`
- **From**
  - `fn from(value: u64) -> Self`
- **From**
  - `fn from(value: i16) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: u128) -> Self`
- **From**
  - `fn from(value: f32) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: u16) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: f64) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: i32) -> Self`
- **From**
  - `fn from(le_bytes: [u8; N]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



