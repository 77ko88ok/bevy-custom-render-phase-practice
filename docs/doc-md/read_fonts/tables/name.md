**read_fonts > tables > name**

# Module: tables::name

## Contents

**Structs**

- [`CharIter`](#chariter) - An iterator over the chars of a name record.
- [`LangTagRecord`](#langtagrecord) - Part of [Name]
- [`MacRomanMapping`](#macromanmapping) - A helper for encoding and decoding Mac OS Roman encoded strings.
- [`Name`](#name) - [Naming table version 1](https://docs.microsoft.com/en-us/typography/opentype/spec/name#naming-table-version-1)
- [`NameRecord`](#namerecord) - [Name Records](https://docs.microsoft.com/en-us/typography/opentype/spec/name#name-records)
- [`NameString`](#namestring) - Entry for a name in the naming table.

**Enums**

- [`Encoding`](#encoding) - The encoding used by the name table.

---

## read_fonts::tables::name::CharIter

*Struct*

An iterator over the chars of a name record.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::name::Encoding

*Enum*

The encoding used by the name table.

**Variants:**
- `Utf16Be`
- `MacRoman`
- `Unknown`

**Methods:**

- `fn new(platform_id: u16, encoding_id: u16) -> Encoding` - Determine the coding from the platform and encoding id.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::name::LangTagRecord

*Struct*

Part of [Name]

**Fields:**
- `length: BigEndian<u16>` - Language-tag string length (in bytes)
- `lang_tag_offset: BigEndian<Offset16>` - Language-tag string offset from start of storage area (in

**Methods:**

- `fn length(self: &Self) -> u16` - Language-tag string length (in bytes)
- `fn lang_tag_offset(self: &Self) -> Offset16` - Language-tag string offset from start of storage area (in
- `fn lang_tag<'a>(self: &Self, data: FontData<'a>) -> Result<NameString<'a>, ReadError>` - Return a type that can decode the string data for this name entry.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::name::MacRomanMapping

*Struct*

A helper for encoding and decoding Mac OS Roman encoded strings.

**Unit Struct**

**Methods:**

- `fn decode(self: Self, raw: u8) -> char` - Convert from a mac-roman encoded byte to a `char`
- `fn encode(self: Self, c: char) -> Option<u8>` - convert from a char to a mac-roman encoded byte, if the char is in the mac-roman charset.



## read_fonts::tables::name::Name

*Struct*

[Naming table version 1](https://docs.microsoft.com/en-us/typography/opentype/spec/name#naming-table-version-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn string_data(self: &Self) -> FontData<'a>` - The FontData containing the encoded name strings.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number (0 or 1)
- `fn count(self: &Self) -> u16` - Number of name records.
- `fn storage_offset(self: &Self) -> u16` - Offset to start of string storage (from start of table).
- `fn name_record(self: &Self) -> &'a [NameRecord]` - The name records where count is the number of records.
- `fn lang_tag_count(self: &Self) -> Option<u16>` - Number of language-tag records.
- `fn lang_tag_record(self: &Self) -> Option<&'a [LangTagRecord]>` - The language-tag records where langTagCount is the number of records.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn count_byte_range(self: &Self) -> Range<usize>`
- `fn storage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn name_record_byte_range(self: &Self) -> Range<usize>`
- `fn lang_tag_count_byte_range(self: &Self) -> Range<usize>`
- `fn lang_tag_record_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::name::NameRecord

*Struct*

[Name Records](https://docs.microsoft.com/en-us/typography/opentype/spec/name#name-records)

**Fields:**
- `platform_id: BigEndian<u16>` - Platform ID.
- `encoding_id: BigEndian<u16>` - Platform-specific encoding ID.
- `language_id: BigEndian<u16>` - Language ID.
- `name_id: BigEndian<NameId>` - Name ID.
- `length: BigEndian<u16>` - String length (in bytes).
- `string_offset: BigEndian<Offset16>` - String offset from start of storage area (in bytes).

**Methods:**

- `fn platform_id(self: &Self) -> u16` - Platform ID.
- `fn encoding_id(self: &Self) -> u16` - Platform-specific encoding ID.
- `fn language_id(self: &Self) -> u16` - Language ID.
- `fn name_id(self: &Self) -> NameId` - Name ID.
- `fn length(self: &Self) -> u16` - String length (in bytes).
- `fn string_offset(self: &Self) -> Offset16` - String offset from start of storage area (in bytes).
- `fn string<'a>(self: &Self, data: FontData<'a>) -> Result<NameString<'a>, ReadError>` - Return a type that can decode the string data for this name entry.
- `fn is_unicode(self: &Self) -> bool`

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::name::NameString

*Struct*

Entry for a name in the naming table.

This provides an iterator over characters.

**Generic Parameters:**
- 'a

**Methods:**

- `fn chars(self: &Self) -> CharIter<'a>` - An iterator over the `char`s in this name.

**Traits:** Copy, Eq

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



