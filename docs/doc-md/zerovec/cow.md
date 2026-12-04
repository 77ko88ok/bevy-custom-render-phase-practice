**zerovec > cow**

# Module: cow

## Contents

**Structs**

- [`VarZeroCow`](#varzerocow) - Copy-on-write type that efficiently represents [`VarULE`] types as their bitstream representation.

---

## zerovec::cow::VarZeroCow

*Struct*

Copy-on-write type that efficiently represents [`VarULE`] types as their bitstream representation.

The primary use case for [`VarULE`] types is the ability to store complex variable-length datastructures
inside variable-length collections like [`crate::VarZeroVec`].

Underlying this ability is the fact that [`VarULE`] types can be efficiently represented as a flat
bytestream.

In zero-copy cases, sometimes one wishes to unconditionally use this bytestream representation, for example
to save stack size. A struct with five `Cow<'a, str>`s is not as stack-efficient as a single `Cow` containing
the bytestream representation of, say, `Tuple5VarULE<str, str, str, str, str>`.

This type helps in this case: It is logically a `Cow<'a, V>`, with some optimizations, that is guaranteed
to serialize as a byte stream in machine-readable scenarios.

During human-readable serialization, it will fall back to the serde impls on `V`, which ought to have
a human-readable variant.

**Generic Parameters:**
- 'a
- V

**Methods:**

- `fn parse_bytes(bytes: &'a [u8]) -> Result<Self, UleError>` - Construct from a slice. Errors if the slice doesn't represent a valid `V`
- `fn parse_owned_bytes(bytes: Box<[u8]>) -> Result<Self, UleError>` - Construct from an owned slice. Errors if the slice doesn't represent a valid `V`
- `fn from_bytes_unchecked(bytes: &'a [u8]) -> Self` - Construct from a slice that is known to represent a valid `V`
- `fn from_encodeable<E>(encodeable: &E) -> Self` - Construct this from an [`EncodeAsVarULE`] version of the contained type
- `fn new_borrowed(val: &'a V) -> Self` - Construct a new borrowed version of this
- `fn new_owned(val: Box<V>) -> Self` - Construct a new borrowed version of this
- `fn is_owned(self: &Self) -> bool` - Whether or not this is owned
- `fn as_bytes(self: &Self) -> &[u8]` - Get the byte representation of this type

**Traits:** Eq

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **From**
  - `fn from(other: Box<V>) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **ZeroFrom**
  - `fn zero_from(other: &'a V) -> Self`
- **From**
  - `fn from(other: &'a V) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **ZeroFrom**
  - `fn zero_from(other: &'a VarZeroCow<'b, V>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, _: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **Deref**
  - `fn deref(self: &Self) -> &V`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



