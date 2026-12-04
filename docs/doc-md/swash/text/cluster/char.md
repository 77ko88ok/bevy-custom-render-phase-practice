**swash > text > cluster > char**

# Module: text::cluster::char

## Contents

**Structs**

- [`Char`](#char) - Character output from the cluster parser.

**Enums**

- [`ShapeClass`](#shapeclass) - Shaping class of a character.

---

## swash::text::cluster::char::Char

*Struct*

Character output from the cluster parser.

**Fields:**
- `ch: char` - The character.
- `offset: u32` - Offset of the character in code units.
- `shape_class: ShapeClass` - Shaping class of the character.
- `joining_type: super::super::JoiningType` - Joining type of the character.
- `ignorable: bool` - True if the character is ignorable.
- `contributes_to_shaping: bool` - True if the character should be considered when mapping glyphs.
- `glyph_id: crate::GlyphId` - Nominal glyph identifier.
- `data: super::UserData` - Arbitrary user data.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## swash::text::cluster::char::ShapeClass

*Enum*

Shaping class of a character.

**Variants:**
- `Reph` - Reph form.
- `Pref` - Pre-base form.
- `Kinzi` - Myanmar three character prefix.
- `Base` - Base character.
- `Mark` - Mark character.
- `Halant` - Halant modifier.
- `MedialRa` - Medial consonant Ra.
- `VMPre` - Pre-base vowel modifier.
- `VPre` - Pre-base dependent vowel.
- `VBlw` - Below base dependent vowel.
- `Anusvara` - Anusvara class.
- `Zwj` - Zero width joiner.
- `Zwnj` - Zero width non-joiner.
- `Control` - Control character.
- `Vs` - Variation selector.
- `Other` - Other character.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



