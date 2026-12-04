**read_fonts > ps > encoding**

# Module: ps::encoding

## Contents

**Enums**

- [`PredefinedEncoding`](#predefinedencoding) - Predefined encodings for Adobe CFF and Type1 fonts.

---

## read_fonts::ps::encoding::PredefinedEncoding

*Enum*

Predefined encodings for Adobe CFF and Type1 fonts.

Encodings map character codes to glyph names.

See <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf#page=37>.

**Variants:**
- `Standard`
- `Expert`
- `IsoLatin1`

**Methods:**

- `fn name(self: &Self, code: u8) -> &'static str` - Converts a character code to the associated glyph name according to
- `fn sid(self: &Self, code: u8) -> Option<Sid>` - Returns the string id for the given character code.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



