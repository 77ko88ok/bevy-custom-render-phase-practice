**swash > palette**

# Module: palette

## Contents

**Structs**

- [`ColorPalette`](#colorpalette) - Collection of colors.
- [`ColorPalettes`](#colorpalettes) - Iterator over a collection of color palettes.

**Enums**

- [`Usability`](#usability) - Theme of a palette with respect to background color.

---

## swash::palette::ColorPalette

*Struct*

Collection of colors.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> u16` - Returns the index of the palette.
- `fn name_id(self: &Self) -> Option<StringId>` - Returns the name identifier for the palette, if available.
- `fn name(self: &Self, language: Option<&str>) -> Option<LocalizedString<'a>>` - Returns the name for the palette, optionally for a particular
- `fn usability(self: &Self) -> Option<Usability>` - Returns the theme usability of the palette, if available.
- `fn len(self: &Self) -> u16` - Returns the number of color entries in the palette.
- `fn is_empty(self: &Self) -> bool` - Returns whether this palette is empty.
- `fn get(self: &Self, index: u16) -> [u8; 4]` - Returns the color for the specified entry in RGBA order.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::palette::ColorPalettes

*Struct*

Iterator over a collection of color palettes.

**Generic Parameters:**
- 'a

**Traits:** Copy

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## swash::palette::Usability

*Enum*

Theme of a palette with respect to background color.

**Variants:**
- `Light` - Usable with light backgrounds.
- `Dark` - Usable with dark backgrounds.
- `Both` - Usable with both light and dark backgrounds.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



