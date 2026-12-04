**font_types > raw**

# Module: raw

## Contents

**Structs**

- [`BigEndian`](#bigendian) - A wrapper around raw big-endian bytes for some type.

**Traits**

- [`FixedSize`](#fixedsize) - A trait for types that have a known, constant size.
- [`Scalar`](#scalar) - A trait for font scalars.

---

## font_types::raw::BigEndian

*Struct*

A wrapper around raw big-endian bytes for some type.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: <T as >::Raw) -> BigEndian<T>` - construct a new `BigEndian<T>` from raw bytes
- `fn from_slice(slice: &[u8]) -> Option<Self>` - Attempt to construct a new raw value from this slice.
- `fn get(self: &Self) -> T` - Convert this raw type to its native representation.
- `fn set(self: & mut Self, value: T)` - Set the value, overwriting the bytes.
- `fn be_bytes(self: &Self) -> &[u8]` - Get the raw big-endian bytes.

**Traits:** FixedSize, AnyBitPattern, Copy, Eq, Zeroable

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **From**
  - `fn from(val: T) -> Self`



## font_types::raw::FixedSize

*Trait*

A trait for types that have a known, constant size.

**Methods:**

- `RAW_BYTE_LEN`: The raw size of this type, in bytes.



## font_types::raw::Scalar

*Trait*

A trait for font scalars.

This is an internal trait for encoding and decoding big-endian bytes.

You do not need to implement this trait directly; it is an implementation
detail of the [`BigEndian`] wrapper.

**Methods:**

- `Raw`: The raw byte representation of this type.
- `from_raw`: Create an instance of this type from raw big-endian bytes
- `to_raw`: Encode this type as raw big-endian bytes
- `read`: Attempt to read a scalar from a slice.



