**font_types > tag**

# Module: tag

## Contents

**Structs**

- [`Tag`](#tag) - An OpenType tag.

**Enums**

- [`InvalidTag`](#invalidtag) - An error representing an invalid tag.

---

## font_types::tag::InvalidTag

*Enum*

An error representing an invalid tag.

This is returned as an error from [`Tag::new_checked`] and
[`Tag::validate`].

**Variants:**
- `InvalidLength(usize)` - The tag was not between 1 and 4 bytes in length.
- `InvalidByte{ pos: usize, byte: u8 }` - The tag contained an invalid byte, not within the printable
- `ByteAfterSpace{ pos: usize }` - The tag contained one or more non-space characters after a space.

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## font_types::tag::Tag

*Struct*

An OpenType tag.

[Per the spec][spec], a tag is a 4-byte array where each byte is in the
printable ASCII range `(0x20..=0x7E)`.

We do not strictly enforce this constraint as it is possible to encounter
invalid tags in existing fonts, and these need to be representable.

When creating new tags we encourage ensuring that the tag is valid,
either by using [`Tag::new_checked`] or by calling [`Tag::validate`] on an
existing tag.

[spec]: https://learn.microsoft.com/en-us/typography/opentype/spec/otff#data-types

**Tuple Struct**: `()`

**Methods:**

- `fn new(src: &[u8; 4]) -> Tag` - Construct a `Tag` from raw bytes.
- `fn new_checked(src: &[u8]) -> Result<Self, InvalidTag>` - Attempt to create a `Tag` from raw bytes.
- `fn from_u32(src: u32) -> Self` - Construct a new `Tag` from a big-endian `u32`, without performing validation.
- `fn from_be_bytes(bytes: [u8; 4]) -> Self` - Create a tag from raw big-endian bytes.
- `fn to_be_bytes(self: Self) -> [u8; 4]` - Return the memory representation of this tag.
- `fn into_bytes(self: Self) -> [u8; 4]` - Return the raw byte array representing this tag.
- `fn validate(self: Self) -> Result<(), InvalidTag>` - Check that the tag conforms with the spec.

**Traits:** Zeroable, Copy, Eq, AnyBitPattern

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &&[u8]) -> bool`
- **Borrow**
  - `fn borrow(self: &Self) -> &[u8; 4]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **FromStr**
  - `fn from_str(src: &str) -> Result<Self, <Self as >::Err>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), std::fmt::Error>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 4]) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), std::fmt::Error>`



