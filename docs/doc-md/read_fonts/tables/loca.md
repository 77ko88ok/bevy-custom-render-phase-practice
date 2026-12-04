**read_fonts > tables > loca**

# Module: tables::loca

## Contents

**Enums**

- [`Loca`](#loca) - The [loca] table.

---

## read_fonts::tables::loca::Loca

*Enum*

The [loca] table.

[loca]: https://docs.microsoft.com/en-us/typography/opentype/spec/loca

**Generic Parameters:**
- 'a

**Variants:**
- `Short(&'a [types::BigEndian<u16>])`
- `Long(&'a [types::BigEndian<u32>])`

**Methods:**

- `fn read(data: FontData<'a>, is_long: bool) -> Result<Self, crate::ReadError>`
- `fn len(self: &Self) -> usize`
- `fn is_empty(self: &Self) -> bool`
- `fn all_offsets_are_ascending(self: &Self) -> bool`
- `fn get_raw(self: &Self, idx: usize) -> Option<u32>` - Attempt to return the offset for a given glyph id.
- `fn get_glyf(self: &Self, gid: GlyphId, glyf: &super::glyf::Glyf<'a>) -> Result<Option<super::glyf::Glyph<'a>>, ReadError>`

**Traits:** ReadArgs, TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, crate::ReadError>`



