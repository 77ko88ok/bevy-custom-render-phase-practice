**bevy_text > error**

# Module: error

## Contents

**Enums**

- [`TextError`](#texterror) - Errors related to the textsystem

---

## bevy_text::error::TextError

*Enum*

Errors related to the textsystem

**Variants:**
- `NoSuchFont` - Font was not found, this could be that the font has not yet been loaded, or
- `NoSuchFontFamily(String)` - Font was not found, this could be that the font has not yet been loaded, or
- `FailedToAddGlyph(u16)` - Failed to add glyph to a newly created atlas for some reason
- `FailedToGetGlyphImage(u16)` - Failed to get scaled glyph image for cache key
- `MissingAtlasLayout` - Missing texture atlas layout for the font
- `MissingAtlasTexture` - Missing texture for the font atlas
- `InconsistentAtlasState` - Failed to find glyph in atlas after it was added
- `DegenerateScaleFactor` - Text cannot be rendered for a scale factor <= zero.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



