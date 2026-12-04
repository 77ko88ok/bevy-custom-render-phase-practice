**zerovec > ule > multi**

# Module: ule::multi

## Contents

**Structs**

- [`MultiFieldsULE`](#multifieldsule) - This type is used by the custom derive to represent multiple [`VarULE`]

---

## zerovec::ule::multi::MultiFieldsULE

*Struct*

This type is used by the custom derive to represent multiple [`VarULE`]
fields packed into a single end-of-struct field. It is not recommended
to use this type directly, use [`Tuple2VarULE`](crate::ule::tuplevar::Tuple2VarULE) etc instead.

Logically, consider it to be `(, , , ..)`
where ` ` etc are potentially different [`VarULE`] types.

Internally, it is represented by a [`VarZeroSlice`] without the length part.

**Generic Parameters:**
- const LEN
- Format

**Tuple Struct**: `()`

**Methods:**

- `fn compute_encoded_len_for(lengths: [usize; LEN]) -> usize` - Compute the amount of bytes needed to support elements with lengths `lengths`
- `fn new_from_lengths_partially_initialized<'a>(lengths: [usize; LEN], output: &'a  mut [u8]) -> &'a  mut Self` - Construct a partially initialized `MultiFieldsULE` backed by a mutable byte buffer
- `fn set_field_at<T, A>(self: & mut Self, idx: usize, value: &A)` - Given a buffer of size obtained by [`Self::compute_encoded_len_for()`], write element A to index idx
- `fn validate_field<T>(self: &Self, index: usize) -> Result<(), UleError>` - Validate field at `index` to see if it is a valid `T` [`VarULE`] type
- `fn get_field<T>(self: &Self, index: usize) -> &T` - Get field at `index` as a value of type T
- `fn from_bytes_unchecked(bytes: &[u8]) -> &Self` - Construct from a byte slice
- `fn as_bytes(self: &Self) -> &[u8]` - Get the bytes behind this value

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **VarULE**
  - `fn validate_bytes(slice: &[u8]) -> Result<(), UleError>` - Note: `MultiFieldsULE` is usually used in cases where one should be calling .`validate_field()` directly for
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`



