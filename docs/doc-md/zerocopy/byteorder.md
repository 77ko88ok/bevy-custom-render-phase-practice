**zerocopy > byteorder**

# Module: byteorder

## Contents

**Modules**

- [`big_endian`](#big_endian) - Numeric primitives stored in
- [`little_endian`](#little_endian) - Numeric primitives stored in
- [`native_endian`](#native_endian) - Numeric primitives stored in
- [`network_endian`](#network_endian) - Numeric primitives stored in

**Structs**

- [`F32`](#f32) - A 32-bit floating point number stored in a given byte order.
- [`F64`](#f64) - A 64-bit floating point number stored in a given byte order.
- [`I128`](#i128) - A 128-bit signed integer stored in a given byte order.
- [`I16`](#i16) - A 16-bit signed integer stored in a given byte order.
- [`I32`](#i32) - A 32-bit signed integer stored in a given byte order.
- [`I64`](#i64) - A 64-bit signed integer stored in a given byte order.
- [`Isize`](#isize) - A word-sized signed integer stored in a given byte order.
- [`U128`](#u128) - A 128-bit unsigned integer stored in a given byte order.
- [`U16`](#u16) - A 16-bit unsigned integer stored in a given byte order.
- [`U32`](#u32) - A 32-bit unsigned integer stored in a given byte order.
- [`U64`](#u64) - A 64-bit unsigned integer stored in a given byte order.
- [`Usize`](#usize) - A word-sized unsigned integer stored in a given byte order.

**Enums**

- [`BigEndian`](#bigendian) - Big-endian byte order.
- [`LittleEndian`](#littleendian) - Little-endian byte order.
- [`Order`](#order) - A value-level representation of [`ByteOrder`].

**Traits**

- [`ByteOrder`](#byteorder) - A type-level representation of byte order.

**Type Aliases**

- [`BE`](#be) - A type alias for [`BigEndian`].
- [`LE`](#le) - A type alias for [`LittleEndian`].
- [`NativeEndian`](#nativeendian) - The endianness used by this platform.
- [`NetworkEndian`](#networkendian) - The endianness used in many network protocols.

---

## zerocopy::byteorder::BE

*Type Alias*: `BigEndian`

A type alias for [`BigEndian`].



## zerocopy::byteorder::BigEndian

*Enum*

Big-endian byte order.

See [`ByteOrder`] for more details.

**Traits:** ByteOrder, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, _: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerocopy::byteorder::ByteOrder

*Trait*

A type-level representation of byte order.

This type is implemented by [`BigEndian`] and [`LittleEndian`], which
represent big-endian and little-endian byte order respectively. This module
also provides a number of useful aliases for those types: [`NativeEndian`],
[`NetworkEndian`], [`BE`], and [`LE`].

`ByteOrder` types can be used to specify the byte order of the types in this
module - for example, [`U32<BigEndian>`] is a 32-bit integer stored in
big-endian byte order.

[`U32<BigEndian>`]: U32

**Methods:**

- `ORDER`: A value-level representation of byte order.



## zerocopy::byteorder::F32

*Struct*

A 32-bit floating point number stored in a given byte order.

`F32` is like the native `f32` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `F32` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`f32` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `F32`
has endianness `O` and that, b) the layout of `f32` has
the platform's native endianness.

`F32` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::F32::new
[`get`]: crate::byteorder::F32::get
[`set`]: crate::byteorder::F32::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: f32) -> F32<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> f32` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: f32)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 4]) -> F32<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 4]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: F32<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: f32)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 4]`
- **Sub**
  - `fn sub(self: Self, rhs: F32<O>) -> F32<O>`
- **Add**
  - `fn add(self: Self, rhs: f32) -> F32<O>`
- **Default**
  - `fn default() -> F32<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &f32) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> F32<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **Div**
  - `fn div(self: Self, rhs: F32<O>) -> F32<O>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: F32<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **Neg**
  - `fn neg(self: Self) -> F32<O>`
- **Div**
  - `fn div(self: Self, rhs: f32) -> F32<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: F32<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: F32<O>) -> F32<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: F32<O>)`
- **From**
  - `fn from(x: f32) -> F32<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> F32<O>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 4]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: F32<O>)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **Rem**
  - `fn rem(self: Self, rhs: F32<O>) -> F32<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 4]) -> bool`
- **From**
  - `fn from(bytes: [u8; 4]) -> F32<O>`
- **Rem**
  - `fn rem(self: Self, rhs: f32) -> F32<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: F32<O>) -> F32<O>`



## zerocopy::byteorder::F64

*Struct*

A 64-bit floating point number stored in a given byte order.

`F64` is like the native `f64` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `F64` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`f64` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `F64`
has endianness `O` and that, b) the layout of `f64` has
the platform's native endianness.

`F64` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::F64::new
[`get`]: crate::byteorder::F64::get
[`set`]: crate::byteorder::F64::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: f64) -> F64<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> f64` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: f64)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 8]) -> F64<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 8]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** IntoBytes, Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: f64) -> F64<O>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 8]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: F64<O>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **Rem**
  - `fn rem(self: Self, rhs: F64<O>) -> F64<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 8]) -> bool`
- **Default**
  - `fn default() -> F64<O>`
- **Rem**
  - `fn rem(self: Self, rhs: f64) -> F64<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(x: F32<O>) -> F64<P>`
- **Add**
  - `fn add(self: Self, rhs: F64<O>) -> F64<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: F64<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: f64)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 8]`
- **Sub**
  - `fn sub(self: Self, rhs: F64<O>) -> F64<O>`
- **Add**
  - `fn add(self: Self, rhs: f64) -> F64<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &f64) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: f64) -> F64<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f64)`
- **Div**
  - `fn div(self: Self, rhs: F64<O>) -> F64<O>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: F64<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f64)`
- **From**
  - `fn from(x: f64) -> F64<O>`
- **Neg**
  - `fn neg(self: Self) -> F64<O>`
- **Div**
  - `fn div(self: Self, rhs: f64) -> F64<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: F64<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Mul**
  - `fn mul(self: Self, rhs: F64<O>) -> F64<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: F64<O>)`
- **From**
  - `fn from(bytes: [u8; 8]) -> F64<O>`



## zerocopy::byteorder::I128

*Struct*

A 128-bit signed integer stored in a given byte order.

`I128` is like the native `i128` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `I128` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`i128` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `I128`
has endianness `O` and that, b) the layout of `i128` has
the platform's native endianness.

`I128` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::I128::new
[`get`]: crate::byteorder::I128::get
[`set`]: crate::byteorder::I128::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: i128) -> I128<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> i128` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: i128)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 16]) -> I128<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 16]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: I128<O>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 16]) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i128)`
- **Not**
  - `fn not(self: Self) -> I128<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: i128) -> I128<O>`
- **Default**
  - `fn default() -> I128<O>`
- **Rem**
  - `fn rem(self: Self, rhs: I128<O>) -> I128<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: I128<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &i128) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: i128)`
- **Rem**
  - `fn rem(self: Self, rhs: i128) -> I128<O>`
- **Neg**
  - `fn neg(self: Self) -> I128<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: I128<O>) -> I128<O>`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: I128<O>)`
- **Add**
  - `fn add(self: Self, rhs: I128<O>) -> I128<O>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 16]`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: I128<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: i128)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, rhs: i128) -> I128<O>`
- **Sub**
  - `fn sub(self: Self, rhs: I128<O>) -> I128<O>`
- **Add**
  - `fn add(self: Self, rhs: i128) -> I128<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &i128) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: I128<O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: i128)`
- **From**
  - `fn from(x: I64<O>) -> I128<P>`
- **Sub**
  - `fn sub(self: Self, rhs: i128) -> I128<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i128)`
- **Shl**
  - `fn shl(self: Self, rhs: I128<O>) -> I128<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(x: I32<O>) -> I128<P>`
- **Div**
  - `fn div(self: Self, rhs: I128<O>) -> I128<O>`
- **From**
  - `fn from(x: i128) -> I128<O>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: I128<O>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: i128)`
- **Shl**
  - `fn shl(self: Self, rhs: i128) -> I128<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: i128) -> I128<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: I128<O>) -> I128<O>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: I128<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: i128)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: I128<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i128)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: I128<O>) -> I128<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: i128) -> I128<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(bytes: [u8; 16]) -> I128<O>`
- **Mul**
  - `fn mul(self: Self, rhs: I128<O>) -> I128<O>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: I128<O>)`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: i128) -> I128<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: i128)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 16]`
- **Mul**
  - `fn mul(self: Self, rhs: i128) -> I128<O>`
- **From**
  - `fn from(x: I16<O>) -> I128<P>`
- **BitOr**
  - `fn bitor(self: Self, rhs: I128<O>) -> I128<O>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: I128<O>)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: i128)`



## zerocopy::byteorder::I16

*Struct*

A 16-bit signed integer stored in a given byte order.

`I16` is like the native `i16` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `I16` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`i16` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `I16`
has endianness `O` and that, b) the layout of `i16` has
the platform's native endianness.

`I16` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::I16::new
[`get`]: crate::byteorder::I16::get
[`set`]: crate::byteorder::I16::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn from_bytes(bytes: [u8; 2]) -> I16<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 2]` - Extracts the bytes of `self` without swapping the byte order.
- `fn new(n: i16) -> I16<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> i16` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: i16)` - Updates the value in place as a primitive type, possibly

**Traits:** FromZeros, Unaligned, TryFromBytes, IntoBytes, Immutable, FromBytes, Copy, Eq, KnownLayout

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(x: I32<P>) -> Result<I16<O>, TryFromIntError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &i16) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: I16<O>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: I16<O>)`
- **TryFrom**
  - `fn try_from(x: I64<P>) -> Result<I16<O>, TryFromIntError>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: i16)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i16)`
- **From**
  - `fn from(x: i16) -> I16<O>`
- **TryFrom**
  - `fn try_from(x: I128<P>) -> Result<I16<O>, TryFromIntError>`
- **Shl**
  - `fn shl(self: Self, rhs: I16<O>) -> I16<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: I16<O>) -> I16<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: I16<O>)`
- **TryFrom**
  - `fn try_from(x: Isize<P>) -> Result<I16<O>, TryFromIntError>`
- **Shl**
  - `fn shl(self: Self, rhs: i16) -> I16<O>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Mul**
  - `fn mul(self: Self, rhs: i16) -> I16<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, rhs: I16<O>) -> I16<O>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: I16<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: I16<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: i16)`
- **From**
  - `fn from(bytes: [u8; 2]) -> I16<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i16)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: I16<O>) -> I16<O>`
- **Rem**
  - `fn rem(self: Self, rhs: I16<O>) -> I16<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: i16) -> I16<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: i16) -> I16<O>`
- **Rem**
  - `fn rem(self: Self, rhs: i16) -> I16<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: i16)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 2]`
- **BitOr**
  - `fn bitor(self: Self, rhs: I16<O>) -> I16<O>`
- **Add**
  - `fn add(self: Self, rhs: I16<O>) -> I16<O>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: I16<O>)`
- **Default**
  - `fn default() -> I16<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: I16<O>)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: i16)`
- **TryFrom**
  - `fn try_from(x: i32) -> Result<I16<O>, TryFromIntError>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: i16)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 2]) -> bool`
- **Not**
  - `fn not(self: Self) -> I16<O>`
- **TryFrom**
  - `fn try_from(x: i64) -> Result<I16<O>, TryFromIntError>`
- **Sub**
  - `fn sub(self: Self, rhs: I16<O>) -> I16<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: i16) -> I16<O>`
- **Add**
  - `fn add(self: Self, rhs: i16) -> I16<O>`
- **TryFrom**
  - `fn try_from(x: i128) -> Result<I16<O>, TryFromIntError>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: I16<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &i16) -> Option<Ordering>`
- **TryFrom**
  - `fn try_from(x: isize) -> Result<I16<O>, TryFromIntError>`
- **Sub**
  - `fn sub(self: Self, rhs: i16) -> I16<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: i16)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i16)`
- **Neg**
  - `fn neg(self: Self) -> I16<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: I16<O>) -> I16<O>`
- **Div**
  - `fn div(self: Self, rhs: I16<O>) -> I16<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: I16<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: I16<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: i16)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 2]`
- **BitXor**
  - `fn bitxor(self: Self, rhs: i16) -> I16<O>`
- **Div**
  - `fn div(self: Self, rhs: i16) -> I16<O>`



## zerocopy::byteorder::I32

*Struct*

A 32-bit signed integer stored in a given byte order.

`I32` is like the native `i32` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `I32` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`i32` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `I32`
has endianness `O` and that, b) the layout of `i32` has
the platform's native endianness.

`I32` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::I32::new
[`get`]: crate::byteorder::I32::get
[`set`]: crate::byteorder::I32::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn from_bytes(bytes: [u8; 4]) -> I32<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 4]` - Extracts the bytes of `self` without swapping the byte order.
- `fn new(n: i32) -> I32<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> i32` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: i32)` - Updates the value in place as a primitive type, possibly

**Traits:** TryFromBytes, IntoBytes, Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, rhs: I32<O>) -> I32<O>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: I32<O>)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: i32)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: I32<O>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 4]) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i32)`
- **Not**
  - `fn not(self: Self) -> I32<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: i32) -> I32<O>`
- **Rem**
  - `fn rem(self: Self, rhs: I32<O>) -> I32<O>`
- **From**
  - `fn from(bytes: [u8; 4]) -> I32<O>`
- **From**
  - `fn from(x: I16<O>) -> I32<P>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: I32<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &i32) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: i32)`
- **Rem**
  - `fn rem(self: Self, rhs: i32) -> I32<O>`
- **Neg**
  - `fn neg(self: Self) -> I32<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: I32<O>) -> I32<O>`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: I32<O>)`
- **Add**
  - `fn add(self: Self, rhs: I32<O>) -> I32<O>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 4]`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: I32<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: i32)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: i32) -> I32<O>`
- **Default**
  - `fn default() -> I32<O>`
- **Sub**
  - `fn sub(self: Self, rhs: I32<O>) -> I32<O>`
- **Add**
  - `fn add(self: Self, rhs: i32) -> I32<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &i32) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: I32<O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: i32)`
- **Sub**
  - `fn sub(self: Self, rhs: i32) -> I32<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i32)`
- **TryFrom**
  - `fn try_from(x: I64<P>) -> Result<I32<O>, TryFromIntError>`
- **Shl**
  - `fn shl(self: Self, rhs: I32<O>) -> I32<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: I32<O>) -> I32<O>`
- **TryFrom**
  - `fn try_from(x: I128<P>) -> Result<I32<O>, TryFromIntError>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: I32<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: i32)`
- **Shl**
  - `fn shl(self: Self, rhs: i32) -> I32<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(x: i64) -> Result<I32<O>, TryFromIntError>`
- **Div**
  - `fn div(self: Self, rhs: i32) -> I32<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: I32<O>) -> I32<O>`
- **TryFrom**
  - `fn try_from(x: i128) -> Result<I32<O>, TryFromIntError>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: I32<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: i32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: I32<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i32)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: I32<O>) -> I32<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: i32) -> I32<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Mul**
  - `fn mul(self: Self, rhs: I32<O>) -> I32<O>`
- **From**
  - `fn from(x: i32) -> I32<O>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: I32<O>)`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: i32) -> I32<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: i32)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 4]`
- **Mul**
  - `fn mul(self: Self, rhs: i32) -> I32<O>`



## zerocopy::byteorder::I64

*Struct*

A 64-bit signed integer stored in a given byte order.

`I64` is like the native `i64` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `I64` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`i64` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `I64`
has endianness `O` and that, b) the layout of `i64` has
the platform's native endianness.

`I64` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::I64::new
[`get`]: crate::byteorder::I64::get
[`set`]: crate::byteorder::I64::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: i64) -> I64<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> i64` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: i64)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 8]) -> I64<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 8]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **Not**
  - `fn not(self: Self) -> I64<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: i64) -> I64<O>`
- **Rem**
  - `fn rem(self: Self, rhs: I64<O>) -> I64<O>`
- **TryFrom**
  - `fn try_from(x: i128) -> Result<I64<O>, TryFromIntError>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: I64<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &i64) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: i64)`
- **From**
  - `fn from(x: I32<O>) -> I64<P>`
- **Rem**
  - `fn rem(self: Self, rhs: i64) -> I64<O>`
- **Neg**
  - `fn neg(self: Self) -> I64<O>`
- **Default**
  - `fn default() -> I64<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: I64<O>) -> I64<O>`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: I64<O>)`
- **Add**
  - `fn add(self: Self, rhs: I64<O>) -> I64<O>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 8]`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: I64<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: i64)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: i64) -> I64<O>`
- **Sub**
  - `fn sub(self: Self, rhs: I64<O>) -> I64<O>`
- **Add**
  - `fn add(self: Self, rhs: i64) -> I64<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &i64) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: I64<O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: i64)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: i64) -> I64<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i64)`
- **Shl**
  - `fn shl(self: Self, rhs: I64<O>) -> I64<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: I64<O>) -> I64<O>`
- **TryFrom**
  - `fn try_from(x: I128<P>) -> Result<I64<O>, TryFromIntError>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: I64<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: i64)`
- **From**
  - `fn from(x: I16<O>) -> I64<P>`
- **Shl**
  - `fn shl(self: Self, rhs: i64) -> I64<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: i64) -> I64<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: I64<O>) -> I64<O>`
- **From**
  - `fn from(x: i64) -> I64<O>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: I64<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: i64)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: I64<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i64)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: I64<O>) -> I64<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: i64) -> I64<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Mul**
  - `fn mul(self: Self, rhs: I64<O>) -> I64<O>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: I64<O>)`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: i64) -> I64<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: i64)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 8]`
- **Mul**
  - `fn mul(self: Self, rhs: i64) -> I64<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: I64<O>) -> I64<O>`
- **From**
  - `fn from(bytes: [u8; 8]) -> I64<O>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: I64<O>)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: i64)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: I64<O>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 8]) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i64)`



## zerocopy::byteorder::Isize

*Struct*

A word-sized signed integer stored in a given byte order.

`Isize` is like the native `isize` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

An `Isize` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`isize` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `Isize`
has endianness `O` and that, b) the layout of `isize` has
the platform's native endianness.

`Isize` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::Isize::new
[`get`]: crate::byteorder::Isize::get
[`set`]: crate::byteorder::Isize::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: isize) -> Isize<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> isize` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: isize)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 8]) -> Isize<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 8]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: isize)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Isize<O>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 8]) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: isize)`
- **Not**
  - `fn not(self: Self) -> Isize<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: isize) -> Isize<O>`
- **Default**
  - `fn default() -> Isize<O>`
- **Rem**
  - `fn rem(self: Self, rhs: Isize<O>) -> Isize<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Isize<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &isize) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: isize)`
- **Rem**
  - `fn rem(self: Self, rhs: isize) -> Isize<O>`
- **Neg**
  - `fn neg(self: Self) -> Isize<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Isize<O>) -> Isize<O>`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: Isize<O>)`
- **Add**
  - `fn add(self: Self, rhs: Isize<O>) -> Isize<O>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 8]`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Isize<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: isize)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, rhs: isize) -> Isize<O>`
- **Sub**
  - `fn sub(self: Self, rhs: Isize<O>) -> Isize<O>`
- **Add**
  - `fn add(self: Self, rhs: isize) -> Isize<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &isize) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Isize<O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: isize)`
- **Sub**
  - `fn sub(self: Self, rhs: isize) -> Isize<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: isize)`
- **Shl**
  - `fn shl(self: Self, rhs: Isize<O>) -> Isize<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: Isize<O>) -> Isize<O>`
- **From**
  - `fn from(x: isize) -> Isize<O>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Isize<O>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: isize)`
- **Shl**
  - `fn shl(self: Self, rhs: isize) -> Isize<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Div**
  - `fn div(self: Self, rhs: isize) -> Isize<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Isize<O>) -> Isize<O>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Isize<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: isize)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Isize<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: isize)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: Isize<O>) -> Isize<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: isize) -> Isize<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(bytes: [u8; 8]) -> Isize<O>`
- **Mul**
  - `fn mul(self: Self, rhs: Isize<O>) -> Isize<O>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Isize<O>)`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: isize) -> Isize<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: isize)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 8]`
- **Mul**
  - `fn mul(self: Self, rhs: isize) -> Isize<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: Isize<O>) -> Isize<O>`
- **From**
  - `fn from(x: I16<O>) -> Isize<P>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: Isize<O>)`



## zerocopy::byteorder::LE

*Type Alias*: `LittleEndian`

A type alias for [`LittleEndian`].



## zerocopy::byteorder::LittleEndian

*Enum*

Little-endian byte order.

See [`ByteOrder`] for more details.

**Traits:** Eq, ByteOrder, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, _: & mut Formatter) -> fmt::Result`



## zerocopy::byteorder::NativeEndian

*Type Alias*: `LittleEndian`

The endianness used by this platform.

This is a type alias for [`BigEndian`] or [`LittleEndian`] depending on the
endianness of the target platform.



## zerocopy::byteorder::NetworkEndian

*Type Alias*: `BigEndian`

The endianness used in many network protocols.

This is a type alias for [`BigEndian`].



## zerocopy::byteorder::Order

*Enum*

A value-level representation of [`ByteOrder`].

**Variants:**
- `BigEndian` - A value-level representation of [`BigEndian`].
- `LittleEndian` - A value-level representation of [`LittleEndian`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerocopy::byteorder::U128

*Struct*

A 128-bit unsigned integer stored in a given byte order.

`U128` is like the native `u128` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

A `U128` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`u128` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `U128`
has endianness `O` and that, b) the layout of `u128` has
the platform's native endianness.

`U128` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::U128::new
[`get`]: crate::byteorder::U128::get
[`set`]: crate::byteorder::U128::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: u128) -> U128<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> u128` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: u128)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 16]) -> U128<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 16]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Rem**
  - `fn rem(self: Self, rhs: u128) -> U128<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: U128<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &u128) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: u128)`
- **Add**
  - `fn add(self: Self, rhs: U128<O>) -> U128<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: U128<O>) -> U128<O>`
- **From**
  - `fn from(x: U16<O>) -> U128<P>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: U128<O>)`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: U128<O>)`
- **From**
  - `fn from(x: U32<O>) -> U128<P>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: u128)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 16]`
- **Sub**
  - `fn sub(self: Self, rhs: U128<O>) -> U128<O>`
- **Add**
  - `fn add(self: Self, rhs: u128) -> U128<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, rhs: u128) -> U128<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &u128) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Sub**
  - `fn sub(self: Self, rhs: u128) -> U128<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: U128<O>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u128)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: u128)`
- **Div**
  - `fn div(self: Self, rhs: U128<O>) -> U128<O>`
- **Shl**
  - `fn shl(self: Self, rhs: U128<O>) -> U128<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: U128<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: u128)`
- **From**
  - `fn from(x: u128) -> U128<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: u128) -> U128<O>`
- **Shl**
  - `fn shl(self: Self, rhs: u128) -> U128<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, rhs: U128<O>) -> U128<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: U128<O>)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: U128<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u128)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: u128)`
- **Mul**
  - `fn mul(self: Self, rhs: U128<O>) -> U128<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: U128<O>) -> U128<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: u128) -> U128<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: U128<O>)`
- **From**
  - `fn from(bytes: [u8; 16]) -> U128<O>`
- **From**
  - `fn from(x: U64<O>) -> U128<P>`
- **Mul**
  - `fn mul(self: Self, rhs: u128) -> U128<O>`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: u128) -> U128<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: u128)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 16]`
- **BitOr**
  - `fn bitor(self: Self, rhs: U128<O>) -> U128<O>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: U128<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: U128<O>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u128)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: u128)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 16]) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: U128<O>) -> U128<O>`
- **Not**
  - `fn not(self: Self) -> U128<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: u128) -> U128<O>`
- **Default**
  - `fn default() -> U128<O>`



## zerocopy::byteorder::U16

*Struct*

A 16-bit unsigned integer stored in a given byte order.

`U16` is like the native `u16` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

A `U16` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`u16` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `U16`
has endianness `O` and that, b) the layout of `u16` has
the platform's native endianness.

`U16` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::U16::new
[`get`]: crate::byteorder::U16::get
[`set`]: crate::byteorder::U16::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: u16) -> U16<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> u16` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: u16)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 2]) -> U16<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 2]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** KnownLayout, FromZeros, IntoBytes, Immutable, FromBytes, Copy, Eq, TryFromBytes, Unaligned

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: U16<O>) -> U16<O>`
- **Shr**
  - `fn shr(self: Self, rhs: u16) -> U16<O>`
- **TryFrom**
  - `fn try_from(x: usize) -> Result<U16<O>, TryFromIntError>`
- **BitOr**
  - `fn bitor(self: Self, rhs: u16) -> U16<O>`
- **Sub**
  - `fn sub(self: Self, rhs: u16) -> U16<O>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: U16<O>)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Div**
  - `fn div(self: Self, rhs: u16) -> U16<O>`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: u16)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: U16<O>)`
- **Shr**
  - `fn shr(self: Self, rhs: U16<O>) -> U16<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: u16)`
- **TryFrom**
  - `fn try_from(x: U32<P>) -> Result<U16<O>, TryFromIntError>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: u16)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 2]) -> bool`
- **BitOr**
  - `fn bitor(self: Self, rhs: U16<O>) -> U16<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **TryFrom**
  - `fn try_from(x: U64<P>) -> Result<U16<O>, TryFromIntError>`
- **Sub**
  - `fn sub(self: Self, rhs: U16<O>) -> U16<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u16)`
- **TryFrom**
  - `fn try_from(x: U128<P>) -> Result<U16<O>, TryFromIntError>`
- **Div**
  - `fn div(self: Self, rhs: U16<O>) -> U16<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shl**
  - `fn shl(self: Self, rhs: u16) -> U16<O>`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: U16<O>)`
- **TryFrom**
  - `fn try_from(x: Usize<P>) -> Result<U16<O>, TryFromIntError>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: u16) -> U16<O>`
- **Rem**
  - `fn rem(self: Self, rhs: u16) -> U16<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: U16<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: U16<O>)`
- **Default**
  - `fn default() -> U16<O>`
- **Add**
  - `fn add(self: Self, rhs: u16) -> U16<O>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: u16)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: U16<O>)`
- **Shl**
  - `fn shl(self: Self, rhs: U16<O>) -> U16<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u16)`
- **PartialEq**
  - `fn eq(self: &Self, other: &u16) -> bool`
- **From**
  - `fn from(x: u16) -> U16<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: U16<O>) -> U16<O>`
- **Rem**
  - `fn rem(self: Self, rhs: U16<O>) -> U16<O>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &u16) -> Option<Ordering>`
- **Add**
  - `fn add(self: Self, rhs: U16<O>) -> U16<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: u16) -> U16<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: U16<O>)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 2]`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: u16) -> U16<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: U16<O>)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: u16)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: U16<O>)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 2]`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **TryFrom**
  - `fn try_from(x: u32) -> Result<U16<O>, TryFromIntError>`
- **Not**
  - `fn not(self: Self) -> U16<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: u16)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: U16<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: u16)`
- **From**
  - `fn from(bytes: [u8; 2]) -> U16<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **TryFrom**
  - `fn try_from(x: u64) -> Result<U16<O>, TryFromIntError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: U16<O>) -> U16<O>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u16)`
- **TryFrom**
  - `fn try_from(x: u128) -> Result<U16<O>, TryFromIntError>`



## zerocopy::byteorder::U32

*Struct*

A 32-bit unsigned integer stored in a given byte order.

`U32` is like the native `u32` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

A `U32` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`u32` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `U32`
has endianness `O` and that, b) the layout of `u32` has
the platform's native endianness.

`U32` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::U32::new
[`get`]: crate::byteorder::U32::get
[`set`]: crate::byteorder::U32::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn new(n: u32) -> U32<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> u32` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: u32)` - Updates the value in place as a primitive type, possibly
- `fn from_bytes(bytes: [u8; 4]) -> U32<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 4]` - Extracts the bytes of `self` without swapping the byte order.

**Traits:** Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes

**Trait Implementations:**

- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: u32)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 4]`
- **Sub**
  - `fn sub(self: Self, rhs: U32<O>) -> U32<O>`
- **Add**
  - `fn add(self: Self, rhs: u32) -> U32<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: u32) -> U32<O>`
- **Default**
  - `fn default() -> U32<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &u32) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Sub**
  - `fn sub(self: Self, rhs: u32) -> U32<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: U32<O>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u32)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: u32)`
- **Div**
  - `fn div(self: Self, rhs: U32<O>) -> U32<O>`
- **TryFrom**
  - `fn try_from(x: U64<P>) -> Result<U32<O>, TryFromIntError>`
- **Shl**
  - `fn shl(self: Self, rhs: U32<O>) -> U32<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: U32<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: u32)`
- **TryFrom**
  - `fn try_from(x: U128<P>) -> Result<U32<O>, TryFromIntError>`
- **Div**
  - `fn div(self: Self, rhs: u32) -> U32<O>`
- **Shl**
  - `fn shl(self: Self, rhs: u32) -> U32<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(x: u64) -> Result<U32<O>, TryFromIntError>`
- **From**
  - `fn from(x: U16<O>) -> U32<P>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: U32<O>) -> U32<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: U32<O>)`
- **TryFrom**
  - `fn try_from(x: u128) -> Result<U32<O>, TryFromIntError>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: U32<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u32)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: u32)`
- **Mul**
  - `fn mul(self: Self, rhs: U32<O>) -> U32<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: U32<O>) -> U32<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: u32) -> U32<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: U32<O>)`
- **From**
  - `fn from(x: u32) -> U32<O>`
- **Mul**
  - `fn mul(self: Self, rhs: u32) -> U32<O>`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: u32) -> U32<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: u32)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 4]`
- **BitOr**
  - `fn bitor(self: Self, rhs: U32<O>) -> U32<O>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: U32<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: U32<O>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u32)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: u32)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 4]) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: U32<O>) -> U32<O>`
- **Not**
  - `fn not(self: Self) -> U32<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: u32) -> U32<O>`
- **From**
  - `fn from(bytes: [u8; 4]) -> U32<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Rem**
  - `fn rem(self: Self, rhs: u32) -> U32<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: U32<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &u32) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: u32)`
- **Add**
  - `fn add(self: Self, rhs: U32<O>) -> U32<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: U32<O>) -> U32<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: U32<O>)`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: U32<O>)`



## zerocopy::byteorder::U64

*Struct*

A 64-bit unsigned integer stored in a given byte order.

`U64` is like the native `u64` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

A `U64` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`u64` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `U64`
has endianness `O` and that, b) the layout of `u64` has
the platform's native endianness.

`U64` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::U64::new
[`get`]: crate::byteorder::U64::get
[`set`]: crate::byteorder::U64::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn from_bytes(bytes: [u8; 8]) -> U64<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 8]` - Extracts the bytes of `self` without swapping the byte order.
- `fn new(n: u64) -> U64<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> u64` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: u64)` - Updates the value in place as a primitive type, possibly

**Traits:** TryFromBytes, IntoBytes, Immutable, FromBytes, Copy, Eq, KnownLayout, FromZeros, Unaligned

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: U64<O>) -> U64<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: U64<O>) -> U64<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: u64) -> U64<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: U64<O>)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Mul**
  - `fn mul(self: Self, rhs: u64) -> U64<O>`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: u64) -> U64<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: u64)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 8]`
- **BitOr**
  - `fn bitor(self: Self, rhs: U64<O>) -> U64<O>`
- **From**
  - `fn from(bytes: [u8; 8]) -> U64<O>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: U64<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: U64<O>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u64)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: u64)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 8]) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: U64<O>) -> U64<O>`
- **Not**
  - `fn not(self: Self) -> U64<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: u64) -> U64<O>`
- **TryFrom**
  - `fn try_from(x: u128) -> Result<U64<O>, TryFromIntError>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Rem**
  - `fn rem(self: Self, rhs: u64) -> U64<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: U64<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &u64) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: u64)`
- **Add**
  - `fn add(self: Self, rhs: U64<O>) -> U64<O>`
- **Default**
  - `fn default() -> U64<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: U64<O>) -> U64<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: U64<O>)`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: U64<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: u64)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 8]`
- **Sub**
  - `fn sub(self: Self, rhs: U64<O>) -> U64<O>`
- **Add**
  - `fn add(self: Self, rhs: u64) -> U64<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: u64) -> U64<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &u64) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Sub**
  - `fn sub(self: Self, rhs: u64) -> U64<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: U64<O>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u64)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: u64)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Div**
  - `fn div(self: Self, rhs: U64<O>) -> U64<O>`
- **Shl**
  - `fn shl(self: Self, rhs: U64<O>) -> U64<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: U64<O>)`
- **From**
  - `fn from(x: U16<O>) -> U64<P>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: u64)`
- **TryFrom**
  - `fn try_from(x: U128<P>) -> Result<U64<O>, TryFromIntError>`
- **From**
  - `fn from(x: U32<O>) -> U64<P>`
- **Div**
  - `fn div(self: Self, rhs: u64) -> U64<O>`
- **Shl**
  - `fn shl(self: Self, rhs: u64) -> U64<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, rhs: U64<O>) -> U64<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: U64<O>)`
- **From**
  - `fn from(x: u64) -> U64<O>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: U64<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u64)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: u64)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerocopy::byteorder::Usize

*Struct*

A word-sized unsigned integer stored in a given byte order.

`Usize` is like the native `usize` type with
two major differences: First, it has no alignment requirement (its alignment is 1).
Second, the endianness of its memory layout is given by the type parameter `O`,
which can be any type which implements [`ByteOrder`]. In particular, this refers
to [`BigEndian`], [`LittleEndian`], [`NativeEndian`], and [`NetworkEndian`].

A `Usize` can be constructed using
the [`new`] method, and its contained value can be obtained as a native
`usize` using the [`get`] method, or updated in place with
the [`set`] method. In all cases, if the endianness `O` is not the same as the
endianness of the current platform, an endianness swap will be performed in
order to uphold the invariants that a) the layout of `Usize`
has endianness `O` and that, b) the layout of `usize` has
the platform's native endianness.

`Usize` implements [`FromBytes`], [`IntoBytes`], and [`Unaligned`],
making it useful for parsing and serialization. See the module documentation for an
example of how it can be used for parsing UDP packets.

[`new`]: crate::byteorder::Usize::new
[`get`]: crate::byteorder::Usize::get
[`set`]: crate::byteorder::Usize::set
[`FromBytes`]: crate::FromBytes
[`IntoBytes`]: crate::IntoBytes
[`Unaligned`]: crate::Unaligned

**Generic Parameters:**
- O

**Tuple Struct**: `()`

**Methods:**

- `fn from_bytes(bytes: [u8; 8]) -> Usize<O>` - Constructs a new value from bytes which are already in `O` byte
- `fn to_bytes(self: Self) -> [u8; 8]` - Extracts the bytes of `self` without swapping the byte order.
- `fn new(n: usize) -> Usize<O>` - Constructs a new value, possibly performing an endianness
- `fn get(self: Self) -> usize` - Returns the value as a primitive type, possibly performing
- `fn set(self: & mut Self, n: usize)` - Updates the value in place as a primitive type, possibly

**Traits:** KnownLayout, FromZeros, Unaligned, TryFromBytes, IntoBytes, Immutable, FromBytes, Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Sub**
  - `fn sub(self: Self, rhs: usize) -> Usize<O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Usize<O>)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: usize)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: usize)`
- **Div**
  - `fn div(self: Self, rhs: Usize<O>) -> Usize<O>`
- **Shl**
  - `fn shl(self: Self, rhs: Usize<O>) -> Usize<O>`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Usize<O>)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: usize)`
- **From**
  - `fn from(x: usize) -> Usize<O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: usize) -> Usize<O>`
- **Shl**
  - `fn shl(self: Self, rhs: usize) -> Usize<O>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(x: U16<O>) -> Usize<P>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Usize<O>) -> Usize<O>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Usize<O>)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Usize<O>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: usize)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: usize)`
- **Mul**
  - `fn mul(self: Self, rhs: Usize<O>) -> Usize<O>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: Usize<O>) -> Usize<O>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: usize) -> Usize<O>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Usize<O>)`
- **From**
  - `fn from(bytes: [u8; 8]) -> Usize<O>`
- **Mul**
  - `fn mul(self: Self, rhs: usize) -> Usize<O>`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Shr**
  - `fn shr(self: Self, rhs: usize) -> Usize<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: usize)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8; 8]`
- **BitOr**
  - `fn bitor(self: Self, rhs: Usize<O>) -> Usize<O>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Usize<O>)`
- **ShlAssign**
  - `fn shl_assign(self: & mut Self, rhs: Usize<O>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: usize)`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: usize)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 8]) -> bool`
- **Rem**
  - `fn rem(self: Self, rhs: Usize<O>) -> Usize<O>`
- **Not**
  - `fn not(self: Self) -> Usize<O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: usize) -> Usize<O>`
- **Default**
  - `fn default() -> Usize<O>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Rem**
  - `fn rem(self: Self, rhs: usize) -> Usize<O>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Usize<O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &usize) -> Option<Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: usize)`
- **Add**
  - `fn add(self: Self, rhs: Usize<O>) -> Usize<O>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Usize<O>) -> Usize<O>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Usize<O>)`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **ShrAssign**
  - `fn shr_assign(self: & mut Self, rhs: Usize<O>)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: usize)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8; 8]`
- **Sub**
  - `fn sub(self: Self, rhs: Usize<O>) -> Usize<O>`
- **Add**
  - `fn add(self: Self, rhs: usize) -> Usize<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, rhs: usize) -> Usize<O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &usize) -> bool`



## Module: big_endian

Numeric primitives stored in
big-endian
byte order.



## Module: little_endian

Numeric primitives stored in
little-endian
byte order.



## Module: native_endian

Numeric primitives stored in
native-endian
byte order.



## Module: network_endian

Numeric primitives stored in
network-endian
byte order.



