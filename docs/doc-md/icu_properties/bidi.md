**icu_properties > bidi**

# Module: bidi

## Contents

**Structs**

- [`BidiMirroringGlyph`](#bidimirroringglyph) - This is a bitpacked combination of the `Bidi_Mirroring_Glyph`,

**Enums**

- [`BidiPairedBracketType`](#bidipairedbrackettype) - The enum represents `Bidi_Paired_Bracket_Type`.

---

## icu_properties::bidi::BidiMirroringGlyph

*Struct*

This is a bitpacked combination of the `Bidi_Mirroring_Glyph`,
`Bidi_Mirrored`, and `Bidi_Paired_Bracket_Type` properties.

**Fields:**
- `mirroring_glyph: Option<char>` - The mirroring glyph
- `mirrored: bool` - Whether the glyph is mirrored
- `paired_bracket_type: BidiPairedBracketType` - The paired bracket type

**Traits:** EnumeratedProperty, Eq, Copy

**Trait Implementations:**

- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`



## icu_properties::bidi::BidiPairedBracketType

*Enum*

The enum represents `Bidi_Paired_Bracket_Type`.

It does not implement [`EnumeratedProperty`], instead it can be obtained
through the bitpacked [`BidiMirroringGlyph`] property.

If you have a use case this property without also needing the [`BidiMirroringGlyph`]
property, and need to optimize data size, please file an issue.

**Variants:**
- `Open` - Represents `Bidi_Paired_Bracket_Type=Open`.
- `Close` - Represents `Bidi_Paired_Bracket_Type=Close`.
- `None` - Represents `Bidi_Paired_Bracket_Type=None`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



