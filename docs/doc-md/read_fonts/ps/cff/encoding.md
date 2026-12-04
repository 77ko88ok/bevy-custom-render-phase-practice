**read_fonts > ps > cff > encoding**

# Module: ps::cff::encoding

## Contents

**Enums**

- [`CustomEncoding`](#customencoding) - Custom mapping from character codes to string ids.
- [`Encoding`](#encoding) - Mapping from character codes to string ids.

---

## read_fonts::ps::cff::encoding::CustomEncoding

*Enum*

Custom mapping from character codes to string ids.

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(&'a [u8], &'a [Supplement])` - Sequence of character codes where the string id is equal to the index
- `Format1(&'a [Range1], &'a [Supplement])` - Sequence of ranges mapping character codes to string ids.

**Methods:**

- `fn new(data: &'a [u8]) -> Result<Self, ReadError>` - Parses a custom encoding from the given data.
- `fn map(self: &Self, charset: &Charset, code: u8) -> Option<GlyphId>` - Maps a character code to a glyph identifier.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::ps::cff::encoding::Encoding

*Enum*

Mapping from character codes to string ids.

See "Encodings" at <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf#page=18>.

**Generic Parameters:**
- 'a

**Variants:**
- `Predefined(crate::encoding::PredefinedEncoding)`
- `Custom(CustomEncoding<'a>)`

**Methods:**

- `fn new(data: &'a [u8], offset: usize) -> Result<Self, ReadError>` - Parses an encoding at the given offset.
- `fn map(self: &Self, charset: &Charset, code: u8) -> Option<GlyphId>` - Maps a character code to a glyph identifier.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



