**read_fonts > font_data**

# Module: font_data

## Contents

**Structs**

- [`FontData`](#fontdata) - A reference to raw binary font data.

---

## read_fonts::font_data::FontData

*Struct*

A reference to raw binary font data.

This is a wrapper around a byte slice, that provides convenience methods
for parsing and validating that data.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Create a new `FontData` with these bytes.
- `fn len(self: &Self) -> usize` - The length of the data, in bytes
- `fn is_empty(self: &Self) -> bool` - `true` if the data has a length of zero bytes.
- `fn split_off(self: &Self, pos: usize) -> Option<FontData<'a>>` - Returns self[pos..]
- `fn take_up_to(self: & mut Self, pos: usize) -> Option<FontData<'a>>` - returns self[..pos], and updates self to = self[pos..];
- `fn slice<impl RangeBounds<usize>>(self: &Self, range: impl Trait) -> Option<FontData<'a>>`
- `fn read_at<T>(self: &Self, offset: usize) -> Result<T, ReadError>` - Read a scalar at the provided location in the data.
- `fn read_be_at<T>(self: &Self, offset: usize) -> Result<BigEndian<T>, ReadError>` - Read a big-endian value at the provided location in the data.
- `fn read_with_args<T>(self: &Self, range: Range<usize>, args: &<T as >::Args) -> Result<T, ReadError>`
- `fn read_ref_at<T>(self: &Self, offset: usize) -> Result<&'a T, ReadError>` - Interpret the bytes at the provided offset as a reference to `T`.
- `fn read_array<T>(self: &Self, range: Range<usize>) -> Result<&'a [T], ReadError>` - Interpret the bytes at the provided offset as a slice of `T`.
- `fn as_bytes(self: &Self) -> &'a [u8]` - Return the data as a byte slice

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **From**
  - `fn from(src: &'a [u8]) -> FontData<'a>`



