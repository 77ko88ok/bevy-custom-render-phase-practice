**read_fonts > offset_array**

# Module: offset_array

## Contents

**Structs**

- [`ArrayOfNullableOffsets`](#arrayofnullableoffsets) - An array of nullable offsets that can be resolved on access.
- [`ArrayOfOffsets`](#arrayofoffsets) - An array of offsets that can be resolved on access.

---

## read_fonts::offset_array::ArrayOfNullableOffsets

*Struct*

An array of nullable offsets that can be resolved on access.

This is identical to [`ArrayOfOffsets`], except that each offset is
allowed to be null.

**Generic Parameters:**
- 'a
- T
- O

**Methods:**

- `fn len(self: &Self) -> usize` - The number of offsets in the array
- `fn is_empty(self: &Self) -> bool` - `true` if the array is empty
- `fn get(self: &Self, idx: usize) -> Option<Result<T, ReadError>>` - Resolve the offset at the provided index.
- `fn iter(self: &Self) -> impl Trait` - Iterate over all of the offset targets.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::offset_array::ArrayOfOffsets

*Struct*

An array of offsets that can be resolved on access.

This bundles up the raw offsets with the data used to resolve them, along
with any arguments needed to resolve those offsets; it provides a simple
ergonomic interface that unburdens the user from needing to manually
determine the appropriate input data and arguments for a raw offset.

**Generic Parameters:**
- 'a
- T
- O

**Methods:**

- `fn len(self: &Self) -> usize` - The number of offsets in the array
- `fn is_empty(self: &Self) -> bool` - `true` if the array is empty
- `fn get(self: &Self, idx: usize) -> Result<T, ReadError>` - Resolve the offset at the provided index.
- `fn iter(self: &Self) -> impl Trait` - Iterate over all of the offset targets.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



