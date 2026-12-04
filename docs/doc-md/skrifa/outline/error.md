**skrifa > outline > error**

# Module: outline::error

## Contents

**Enums**

- [`DrawError`](#drawerror) - Errors that may occur when drawing glyphs.

---

## skrifa::outline::error::DrawError

*Enum*

Errors that may occur when drawing glyphs.

**Variants:**
- `NoSources` - No viable sources were available.
- `GlyphNotFound(read_fonts::types::GlyphId)` - The requested glyph was not present in the font.
- `InsufficientMemory` - Exceeded memory limits when loading a glyph.
- `RecursionLimitExceeded(read_fonts::types::GlyphId)` - Exceeded a recursion limit when loading a glyph.
- `TooManyPoints(read_fonts::types::GlyphId)` - Glyph outline contains too many points.
- `HintingFailed(HintError)` - Error occurred during hinting.
- `InvalidAnchorPoint(read_fonts::types::GlyphId, u16)` - An anchor point had invalid indices.
- `PostScript(CffError)` - Error occurred while loading a PostScript (CFF/CFF2) glyph.
- `ToPath(ToPathError)` - Conversion from outline to path failed.
- `Read(ReadError)` - Error occurred when reading font data.
- `HarfBuzzHintingUnsupported` - HarfBuzz style drawing with hints is not supported

**Traits:** Error

**Trait Implementations:**

- **From**
  - `fn from(e: ReadError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(e: ToPathError) -> Self`
- **From**
  - `fn from(value: HintError) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: CffError) -> Self`



