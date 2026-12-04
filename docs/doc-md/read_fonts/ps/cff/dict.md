**read_fonts > ps > cff > dict**

# Module: ps::cff::dict

## Contents

**Enums**

- [`Entry`](#entry) - PostScript DICT Operator with its associated operands.
- [`Operator`](#operator) - PostScript DICT operator.
- [`Token`](#token) - Either a PostScript DICT operator or a (numeric) operand.

**Functions**

- [`entries`](#entries) - Given a byte slice containing DICT data, returns an iterator yielding
- [`tokens`](#tokens) - Given a byte slice containing DICT data, returns an iterator yielding

---

## read_fonts::ps::cff::dict::Entry

*Enum*

PostScript DICT Operator with its associated operands.

**Variants:**
- `Version(crate::string::Sid)`
- `Notice(crate::string::Sid)`
- `FullName(crate::string::Sid)`
- `FamilyName(crate::string::Sid)`
- `Weight(crate::string::Sid)`
- `FontBbox([crate::types::Fixed; 4])`
- `CharstringsOffset(usize)`
- `PrivateDictRange(std::ops::Range<usize>)`
- `VariationStoreOffset(usize)`
- `Copyright(crate::string::Sid)`
- `IsFixedPitch(bool)`
- `ItalicAngle(crate::types::Fixed)`
- `UnderlinePosition(crate::types::Fixed)`
- `UnderlineThickness(crate::types::Fixed)`
- `PaintType(i32)`
- `CharstringType(i32)`
- `FontMatrix(crate::transform::ScaledFontMatrix)`
- `StrokeWidth(crate::types::Fixed)`
- `FdArrayOffset(usize)`
- `FdSelectOffset(usize)`
- `BlueValues(crate::Blues)`
- `OtherBlues(crate::Blues)`
- `FamilyBlues(crate::Blues)`
- `FamilyOtherBlues(crate::Blues)`
- `SubrsOffset(usize)`
- `VariationStoreIndex(u16)`
- `BlueScale(crate::types::Fixed)`
- `BlueShift(crate::types::Fixed)`
- `BlueFuzz(crate::types::Fixed)`
- `LanguageGroup(i32)`
- `ExpansionFactor(crate::types::Fixed)`
- `Encoding(usize)`
- `Charset(usize)`
- `UniqueId(i32)`
- `Xuid`
- `SyntheticBase(i32)`
- `PostScript(crate::string::Sid)`
- `BaseFontName(crate::string::Sid)`
- `BaseFontBlend`
- `Ros{ registry: crate::string::Sid, ordering: crate::string::Sid, supplement: crate::types::Fixed }`
- `CidFontVersion(crate::types::Fixed)`
- `CidFontRevision(crate::types::Fixed)`
- `CidFontType(i32)`
- `CidCount(u32)`
- `UidBase(i32)`
- `FontName(crate::string::Sid)`
- `StdHw(crate::types::Fixed)`
- `StdVw(crate::types::Fixed)`
- `DefaultWidthX(crate::types::Fixed)`
- `NominalWidthX(crate::types::Fixed)`
- `StemSnapH(crate::StemSnaps)`
- `StemSnapV(crate::StemSnaps)`
- `ForceBold(bool)`
- `InitialRandomSeed(i32)`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::cff::dict::Operator

*Enum*

PostScript DICT operator.

See "Table 9 Top DICT Operator Entries" and "Table 23 Private DICT
Operators" at <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf>

**Variants:**
- `Version`
- `Notice`
- `FullName`
- `FamilyName`
- `Weight`
- `FontBbox`
- `CharstringsOffset`
- `PrivateDictRange`
- `VariationStoreOffset`
- `Copyright`
- `IsFixedPitch`
- `ItalicAngle`
- `UnderlinePosition`
- `UnderlineThickness`
- `PaintType`
- `CharstringType`
- `FontMatrix`
- `StrokeWidth`
- `FdArrayOffset`
- `FdSelectOffset`
- `BlueValues`
- `OtherBlues`
- `FamilyBlues`
- `FamilyOtherBlues`
- `SubrsOffset`
- `VariationStoreIndex`
- `BlueScale`
- `BlueShift`
- `BlueFuzz`
- `LanguageGroup`
- `ExpansionFactor`
- `Encoding`
- `Charset`
- `UniqueId`
- `Xuid`
- `SyntheticBase`
- `PostScript`
- `BaseFontName`
- `BaseFontBlend`
- `Ros`
- `CidFontVersion`
- `CidFontRevision`
- `CidFontType`
- `CidCount`
- `UidBase`
- `FontName`
- `StdHw`
- `StdVw`
- `DefaultWidthX`
- `NominalWidthX`
- `Blend`
- `StemSnapH`
- `StemSnapV`
- `ForceBold`
- `InitialRandomSeed`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::cff::dict::Token

*Enum*

Either a PostScript DICT operator or a (numeric) operand.

**Variants:**
- `Operator(Operator)` - An operator parsed from a DICT.
- `Operand(super::Number, Option<crate::BcdComponents>)` - A number parsed from a DICT. If the source was in

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(value: T) -> Self`
- **From**
  - `fn from(value: Operator) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::cff::dict::entries

*Function*

Given a byte slice containing DICT data, returns an iterator yielding
each operator with its associated operands.

This performs appropriate type conversions, decodes deltas and applies
blending.

If processing a Private DICT from a CFF2 table and an item variation
store is present, then `blend_state` must be provided.

```rust
fn entries<'a>(dict_data: &'a [u8], blend_state: Option<super::blend::BlendState<'a>>) -> impl Trait
```



## read_fonts::ps::cff::dict::tokens

*Function*

Given a byte slice containing DICT data, returns an iterator yielding
raw operands and operators.

This does not perform any additional processing such as type conversion,
delta decoding or blending.

```rust
fn tokens(dict_data: &[u8]) -> impl Trait
```



