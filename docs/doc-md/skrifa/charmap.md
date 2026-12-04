**skrifa > charmap**

# Module: charmap

## Contents

**Structs**

- [`Charmap`](#charmap) - Mapping of characters to nominal glyph identifiers.
- [`MappingIndex`](#mappingindex) - Cacheable indices of selected mapping tables for materializing a character
- [`Mappings`](#mappings) - Iterator over all mappings of character to nominal glyph identifier
- [`VariantMappings`](#variantmappings) - Iterator over all mappings of character and variation selector to

---

## skrifa::charmap::Charmap

*Struct*

Mapping of characters to nominal glyph identifiers.

The mappings are derived from the [cmap](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap)
table. Depending on the font, the returned mapping may have entries that point to virtual/phantom glyph
ids beyond the `num_glyphs` entry of the `maxp` table, which are only used during the shaping process,
for example.

## Obtaining a Charmap

Typically a Charmap is acquired by calling [charmap](crate::MetadataProvider::charmap) on a [FontRef].

## Selection strategy

Fonts may contain multiple subtables in various formats supporting different encodings. The selection
strategy implemented here is designed to choose mappings that capture the broadest available Unicode
coverage:

* Unicode characters: a symbol mapping subtable is selected if available. Otherwise, subtables supporting
  the Unicode full repertoire or Basic Multilingual Plane (BMP) are preferred, in that order. Formats
  [4](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#format-4-segment-mapping-to-delta-values)
  and [12](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#format-12-segmented-coverage) are
  supported.

* Unicode variation sequences: these are provided by a format
  [14](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#format-14-unicode-variation-sequences)
  subtable.


**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new character map from the given font.
- `fn has_map(self: &Self) -> bool` - Returns true if a suitable Unicode character mapping is available.
- `fn is_symbol(self: &Self) -> bool` - Returns true if a symbol mapping was selected.
- `fn has_variant_map(self: &Self) -> bool` - Returns true if a Unicode variation sequence mapping is available.
- `fn map<impl Into<u32>>(self: &Self, ch: impl Trait) -> Option<GlyphId>` - Maps a character to a nominal glyph identifier.
- `fn mappings(self: &Self) -> Mappings<'a>` - Returns an iterator over all mappings of codepoint to nominal glyph
- `fn map_variant<impl Into<u32>, impl Into<u32>>(self: &Self, ch: impl Trait, selector: impl Trait) -> Option<MapVariant>` - Maps a character and variation selector to a nominal glyph identifier.
- `fn variant_mappings(self: &Self) -> VariantMappings<'a>` - Returns an iterator over all mappings of character and variation

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## skrifa::charmap::MappingIndex

*Struct*

Cacheable indices of selected mapping tables for materializing a character
map.

Since [`Charmap`] carries a lifetime, it is difficult to store in a cache.
This type serves as an acceleration structure that allows for construction
of a character map while skipping the search for the most suitable Unicode
mappings.

**Methods:**

- `fn new(font: &FontRef) -> Self` - Finds the indices of the most suitable Unicode mapping tables in the
- `fn charmap<'a>(self: &Self, font: &FontRef<'a>) -> Charmap<'a>` - Creates a new character map for the given font using the tables referenced by

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::charmap::Mappings

*Struct*

Iterator over all mappings of character to nominal glyph identifier
in a character map.

This is created with the [`Charmap::mappings`] method.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## skrifa::charmap::VariantMappings

*Struct*

Iterator over all mappings of character and variation selector to
nominal glyph identifier in a character map.

This is created with the [`Charmap::variant_mappings`] method.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



